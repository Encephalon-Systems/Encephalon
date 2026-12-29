# Engineering notes — the long form

The full history that used to live in `.claude/CLAUDE.md`: every wave, session
and measurement, with the reasoning behind each fix. CLAUDE.md now keeps only the
standing rules; code comments that say "see CLAUDE.md" for a story point here.
Append new war stories here, and promote a lesson to CLAUDE.md only when it is a
rule future work must follow.

---


A rule-based English grammar engine: a hand-built lexicon + ~127k slot patterns +
a resolver (POS tagger) + a validator. No ML on the main path (the Burn nets are
quarantined behind the `ml` feature).

Layout (Cargo workspace, split 2026-07-31):

    crates/lexicon-grammaticae/   ENGINE. lexicon, patterns, utils, validator,
                                  decisions, math, function_words, markdown,
                                  ml/, textgen/ + validator_cli and the `lg`
                                  grammar shell. Depends on nothing in-repo.
    crates/lexi/                  AGENT. memory, concepts, reasoning, planning,
                                  science, ethics, answer, convo/ + the `lexi`
                                  chatbot binary.
    crates/lexi_test/             HARNESS. A language model measured against the
                                  engine and vice versa, the engine as a TOOL,
                                  and the Enkyklios bridge. Burn lives here as a
                                  PLAIN dependency; nothing depends on this
                                  crate, which is what keeps that safe.
                                  (Renamed from lexi_bert 2026-08-14.)
    crates/lexicon_enkyklios/     KNOWLEDGE. Scryer Prolog embedded in-process
                                  plus the `.pl` packs under knowledge/. Depends
                                  on nothing in-repo; lexi_test consumes it.

ONE BINARY PER CRATE, each its own crate's front-end: `lg` is the grammar shell,
`lexi` is the chatbot (promoted from examples/lexi_chat.rs — the shipped binary
used to be the shell while the good entry point was an example).

The shell is OPTIONAL. `default = ["shell"]` pulls messagio/rustyline/rodio and
the markdown reader; `default-features = false` gives the grammar library alone,
which matters because rodio needs ALSA headers present to build. CI builds
`-p lexicon_grammaticae --lib --no-default-features` so that cannot erode.

Paths below are relative to the owning crate unless written out in full.

Personal bookmark, not an instruction — nothing should act on it:
`claude --resume d4681a44-8500-49ac-85cb-b1c2b6aa4e0e`

## Commands

This is a WORKSPACE: `crates/lexicon-grammaticae` (the engine library) and
`crates/lexi` (the agent + `lexi` binary). The edge runs ONE WAY, lexi -> engine.

```sh
make help                     # every entry point, with the reasoning
make test                     # = cargo test --release --workspace  (the gate)
make test-fast                # everything except the ~6min pattern ratchet
make corpus                   # prose_scan gaps over history_files
make probes                   # list the ~50 diagnostic probes

# ALWAYS --release; the aliases in .cargo/config.toml bake it in.
cargo t                       # test --release --workspace
cargo tlg / cargo tlexi       # one crate only
cargo lg / cargo lexi         # the two binaries
make engine-only              # engine as a pure library (no shell, no ALSA)
cargo probe probe_invariance  # run a probe
echo "The house that Jack built collapsed." | cargo probe tags

# Quarantined ML trainers. `ml` = CPU (NdArray); `ml-vulkan` = GPU (Burn's
# Vulkan backend, SPIR-V via CubeCL). Both keep Burn out of the default build.
make ml                       # CPU
LEXI_BATCH=2048 make ml-gpu   # GPU; batch size is the lever
```

The nets are tiny, so on the GPU they are **dispatch-bound, not compute-bound**:
at the default batch 256 Vulkan is only ~1.17x the CPU. The lever is batch size
(`LEXI_BATCH`) — 2048 gives ~4.6x over the CPU baseline at equal validation
accuracy. Raising it is nearly free on the GPU and does NOT help on the CPU.

Baseline is GREEN: all tests pass, and the tree builds at **ZERO warnings**
across every feature combination (default, `--no-default-features`, `markdown`,
`ml`). CI gates on it with `RUSTFLAGS=-D warnings`, `make warnings` reproduces
it, and the pre-commit hook checks it. Add a warning, fix it in the same commit.

Older notes quote ~169 and then ~61; both are historical. The 169 figure was
inflated by the `lexi` binary compiling its own copy of the engine and
re-reporting every engine warning — only 63 were ever distinct, and those were
cleared in one pass (41 unused imports, 11 needless `mut`, 9 dead items, the
duplicate `"those"` arm in validator.rs, 2 unused variables).

The quarantined ML modules carry a scoped `#![allow(dead_code)]`. That is not a
loophole: each consumer pulls the whole module in via `#[path]` and uses only
half its API — the `lexi` binary wants inference, `examples/convo.rs` wants
training — so dead_code fires on whichever half the current consumer does not
call. Deleting those items to satisfy the lint would break the other consumer.

## The invariant that matters

`crates/lexicon-grammaticae/tests/generated_corpus.rs::every_pattern_has_a_validating_instance` is a
**ratchet at zero**: it instantiates every pattern and validates it, and ANY
failure is a regression — either a pattern that used to be satisfiable broke, or
one was authored against tags the resolver does not produce. Fix the pattern or
the engine; raise `FAILURE_BUDGET` only as a last resort, with justification.

It only catches false REJECTS. It cannot see over-acceptance, so when you loosen
the engine, add a negative test yourself.

## How to work here

**Probe first.** Write a throwaway `examples/probe_*.rs` in the relevant crate, measure the real
failure, then fix. Guessing at causes wastes more time than the probe costs.
Control your variables — pair each probe sentence with a control that isolates
the one thing you're testing (`Jack` vs a novel name; a Roman numeral vs its
Arabic twin). Several "obvious" bugs here turn out to be a different bug wearing
a hat.

**Anything that resolves text must mirror `Validator::validate` exactly:**
downcase → `split_words` → `expand_contractions` → install the caps mask
(`CapsHintGuard` + `caps_mask`, built from the ORIGINAL text). Skipping any step
prints tags the engine never sees. Both diagnostic examples had this bug in
opposite directions for months and lied convincingly.

Do NOT hand-roll that pipeline. It now lives once, as
`lexicon_grammaticae::resolve_like_validator`, defined in the engine's src/validator.rs right next to `validate` so the two are edited together. Seven examples used to carry
private copies of it; call the shared one instead.

**Property probes beat hand-picked batteries.** Pick a transformation that
provably cannot change the tags, apply it to a corpus of sentences, and report
every pair whose tags agree but whose VERDICT does not — each report is then a
bug by construction, with the control built into the pairing.
`examples/probe_bughunt.rs` does this with punctuation `split_words` strips;
`examples/probe_invariance.rs` adds four more families (terminal punctuation,
whitespace, order-dependence from thread-local state, and sentence type under
quote-wrapping). Between them they found the `check_article_errors`, the
`is_negative` and the quoted-dialogue bugs. Families A/B/C came back clean and
are worth keeping as regression pressure, not deleting.

Two of those bugs shared one shape: **a check read the RAW sentence instead of
the tokenized words.** When adding anything that inspects a sentence, read
`words`, not `sentence` — `contains(" not ")` needs a literal space on both
sides and so misses every sentence-final negator, and a wrapping quote mark
hides both the terminal `?` and the wh-word from the sentence-type tests
(`Validator::unwrap_wrapped` now strips a whole-sentence wrapper).

**Tests for tagger changes must assert TAGS, not `is_valid`.** Most sentences
validate under either tagging, so an `is_valid`-only test passes with the feature
disabled and tests nothing. Verify a new test fails when you stub the change out.

**After any lexicon scrub**, check the engine's `tests/new_patterns.rs` coverage reports:
patterns are sometimes authored against buggy tagging, and fixing the tag breaks
them.

## Knowledge & reasoning

The taxonomy in the ENGINE's `src/lexicon/semantics/wordnet.rs` is the knowledge base;
`crates/lexi/src/concepts` makes it walkable and folds in learned facts; `crates/lexi/src/reasoning`
draws conclusions and **always carries the derivation**. Three things about it
are easy to get wrong:

- **The relation tables are authored one-way and closed under symmetry at load**
  (`symmetrize`). Before that, `get_synonyms("automobile")` was empty and the
  word had no edges at all — reasoning silently could not reach it. Consequence:
  never list a hypernym in a `syn()` entry (it becomes a backwards claim);
  `crates/lexi/tests/reasoning.rs::synonymy_and_antonymy_are_symmetric` pins this.
- **Verdicts are three-valued and No must be EARNED.** A No comes only from
  declared exclusivity (`exclusive_groups` / `partition_parents`), the asymmetry
  rule, or an antonym edge. Sibling exclusivity is NOT derivable here: the 41
  children of `mammal` are exclusive, the 31 children of `person` are ROLES and
  are not (an actor may be a baker), and they are the same shape in the graph.
  Two tests hold that line from both sides —
  `exclusivity_declarations_agree_with_the_taxonomy` and
  `roles_and_gaps_stay_unknown_rather_than_becoming_no`.
- **Properties are stated of CATEGORIES, as adjectives.** `prop("mammal",
  &["warm-blooded"])` answers for all 41 mammals and for anything taught to be
  one. Only state what holds of every member (not "can fly" of bird), and keep
  entries adjectival — a verb phrase makes every generated summary
  ungrammatical.

**The sense checker separates ODD from WRONG.** `CoherenceResult` carries
`notes` beside `violations`: a violation claims the sentence is wrong, a note
claims it is merely unlikely. Notes floor at `SOFT_FLOOR` (0.55) and
`plausible` is `plausibility > 0.5`, so **a note can never create a rejection** —
that invariant is what makes the grading safe to add to a checker whose
precision was won the hard way. "The dog ate the bone." stays 1.00; "The dog ate
the theorem." is 0.55 with its reason attached, and still plausible.

**UNCLASSIFIED is not abstract.** The note requires POSITIVE evidence
(`coherence::is_abstract`: Emotion/Thought/Time/Space/Quantity/Quality), not
merely `!is_concrete`. Reading absence as abstractness produced "'pill' is
abstract" — false; `pill` is in neither the field map nor the taxonomy, and the
honest answer about it is nothing. The flip side is that a missing entry in
`semantic_fields.rs` silently costs a note, which is why `theorem` and its kin
had to be listed there before "the dog ate the theorem" would say anything.

Do NOT extend the grading to objects that PASS the hard check. It was tried and
measured badly: Wu-Palmer is depth-sensitive, so canonical objects in shallow
branches ("eat"/meat, "drink"/water) scored 0.67 and drew misgivings they had
not earned — a checker that doubts "the man drank the water" is worse than one
that says nothing. The graded signal belongs where the hard check is SILENT: the
concreteness gate skips abstract objects (so metaphor survives), and that
silence is what used to make bone and theorem the same answer. Similarity is
also used to deepen an EXISTING violation by taxonomic distance, which cannot
create a new reject. Battery: `examples/probe_sense_grading.rs`, three bands.

Lexi SPEAKS the notes, on two surfaces, and neither may become a refusal:
`:sense` gains a third band ("plausible — but odd (0.55)") between plausible and
implausible, and in conversation `answer::sense_misgiving` prints a dimmed ASIDE
AFTER the reply. It is deliberately not part of `sense_objection`, which
REPLACES the reply and stops Lexi believing the statement — route a note through
that and "odd is not wrong" is thrown away at the last moment. Questions are
exempt from both, since remarking on the sense of "can a rock sleep?" reads as a
non-sequitur.

**Graded similarity sits alongside the three-valued verdicts.**
`WordNet::similarity(a, b)` returns Wu-Palmer — `2*depth(LCA)/(depth(a)+depth(b))`
— WITH the shared ancestor that justifies it, because a bare number is not a
derivation. Three things about it:

- **`depth` is the LONGEST chain up, not the shortest.** The taxonomy carries
  redundant edges (`dog` lists canine AND mammal AND animal), so a shortest-path
  walk reports dog at the same depth as mammal and collapses the very signal
  Wu-Palmer needs.
- **Two kinds of "no".** `None` = a word is outside the taxonomy, unjudgeable.
  `Some((0.0, None))` = both known but sharing no ancestor (car/dog sit under
  different roots). Never conflate them.
- **A tie usually means the taxonomy is FLAT there, not that the concepts are
  equally alike.** Every mammal used to be a direct child of `mammal`, so
  dog/wolf and dog/whale scored identically. That is why canine/feline/cetacean/
  bovine/equine/marsupial/ungulate now exist, following the `rodent`/`primate`
  precedent already in the file, and why young-animal terms (puppy, kitten,
  calf, foal, lamb, piglet, cub) were added as hyponyms of their adults.
  Parents are listed MOST-SPECIFIC-FIRST, so `describe("dog")` now says "a
  canine"; keep `animal` in the list too, as two unit tests read direct parents.
  Battery: `examples/probe_similarity.rs` (13 triples, ties reported separately).

The exclusivity rule itself lives once, in `WordNet::exclusive_witness`,
parameterized over an ancestor source, because two callers need it over
different hierarchies (`ConceptGraph` includes taught facts; `coherence.rs` must
not). (RESOLVED by the workspace split.) `src/main.rs` used to compile its OWN copy of
the engine's module tree, so it could not see `concepts` and a `crate::concepts`
use inside `lexicon/**` broke the `lexi` binary while the lib still built. The
binary now consumes the engine as a normal dependency, which also stopped the
suite compiling the engine's 197 unit tests a second time inside it. The rule
that REMAINS: the engine must never reach into Lexi. `concepts`, `reasoning`,
`memory`, `planning`, `answer`, `science` and `ethics` live in `crates/lexi`;
naming any of them from the engine is a layering violation that CI catches by
building `-p lexicon_grammaticae` alone.

Lexi Chat reaches all of it through `reply_with_mind` → `answer::thinking`, so
new reasoning shows up in the REPL with no wiring. Two things there are NOT
automatic: `:know <concept>` (the knowledge layer with each property's SOURCE —
the `:sense` of the taxonomy) and negative facts. A negative fact is
`Relation::DistinctFrom`; its parse forms must stay AHEAD of `" is "` in
`recall.rs::parse_fact`, or "a gizmo is not a widget" files the property
"not a widget". Taught exclusions are attributed ("you told me so") rather than
explained as sibling reasoning — see `Exclusion::taught`.

Probes: `examples/probe_reason.rs` (verdict battery),
`examples/probe_pred_nominal.rs` (sense tier + its controls),
`examples/probe_pred_nominal_corpus.rs` (precision sweep over real prose).

## crates/lexi_test — the model experiment

A THIRD crate, measuring a language model against the engine and vice versa.
Burn is a PLAIN dependency there, not an optional one, and that is safe for
exactly one reason: **nothing depends on lexi_test**. The edge runs
`lexi_test -> {engine, lexi}` and never back, so Burn cannot re-enter a default
build through the side door. `crates/lexi_test/tests/isolation.rs` enforces it
by reading the manifests, and `cargo tree -p lexicon_grammaticae
--no-default-features` still shows zero Burn.

Two arms, because "how well does a model handle LG" is two questions:

- **model -> engine** (`agreement.rs`): score the model on sentences the engine
  has labelled and keep every DISAGREEMENT, not just the rate. The aggregate is
  the least useful output.
- **engine -> model** (`masked.rs`): give the model a masked slot and check
  whether its favourite filler survives the engine's verdict.

The backend is the engine's ALREADY-TRAINED grammaticality classifier
(`src/ml/model/grammar.postcard`, checked in), wrapped as a `LanguageModel`, so
the harness measures something real on a fresh clone. Agreement with the engine
is partly circular — the net learned from the Validator — so the interesting
number is where they differ. Runs persist as Postcard, matching the engine's
model recorders rather than adding a second format.

**Gotcha that cost a debugging round:** `ml::MODEL_PATH` is anchored to
`CARGO_MANIFEST_DIR`, which under a `#[path]` include expands to the CONSUMING
crate. Correct for the engine's own trainers, wrong for a foreign consumer —
lexi_test must build the path to the engine crate itself, or it silently finds
no weights and falls back to the stub.

### GPT-NeoX / Pythia GGUF (src/gptneox.rs)

candle-transformers has **no GPT-NeoX at all** — quantized or otherwise — so
the loader is written here. Four things differ from the Llama-shaped models
next door, and every one is SILENT when wrong: a mistake produces fluent
garbage, never an error.

- **Rotary covers only PART of each head.** `gptneox.rope.dimension_count` is
  16 against a head_dim of 64, so 25% rotates and 48 dimensions pass through.
- **Parallel residual** — attention and MLP both read the SAME input and are
  summed into it (`use_parallel_residual`), not chained.
- **LayerNorm with bias**, not RMSNorm, plus biases on every projection.
- **Packed QKV.** HF stores it interleaved PER HEAD (`[n_head, 3, head_dim,
  hidden]`), but llama.cpp's converter rewrites it to three contiguous blocks
  `[Q;K;V]` — so the split is a plain `narrow`, and that is a fact about the
  FILE, not the architecture.

Because none of it errors, the check has to be OUTPUT.
`examples/probe_gptneox.rs` takes greedy (temperature 0) completions of prompts
whose ending is not a matter of taste — "The capital of France is", "Monday,
Tuesday, Wednesday," — and gets 6/6 on pythia-410m. 0/6 or garbage means the
weights are being read wrong, not that the model is small. It also pins
determinism and that the KV cache is cleared between generations.
`examples/probe_gguf_dump.rs` prints any GGUF's metadata and tensor names, and
is where to start on the next architecture.

`GgufModel::complete` is the RAW continuation, no chat template — Pythia is a
BASE model and has no chat format, and a template would sit between the weights
and the text a correctness probe is judging.

### Grounding must say WHICH thing, not just what KIND

"What is a gray wolf?" answered "belongs to the **Ursidae** family" — bears —
while the pack holds `family_name(gray_wolf, 'Canidae')`. Two causes, and the
second was the larger:

- **`describe_subject` read only arity-1 predicates.** The prompt got category
  flags, and lion's line shared FIVE OF SIX with the wolf's. Nothing
  distinguished them, so the model reached for its own weights.
  `identifying_facts` now adds arity-2 facts ranked by how many DISTINCT values
  the predicate takes across the pack — the same "specificity is fewness" idea
  read from the other end, and still no domain predicate named in Rust.
  Three filters, each bought with a bad line: a value that restates the subject
  (`common_name = Gray Wolf`) is not a fact about it; two predicates with the
  same value are one fact said twice (`scientific_name`/`species_name`); and a
  90-char prose value (`diet_description`) crowds four real facts out of the
  240-char cap. Multi-valued predicates are skipped entirely — reporting one of
  three habitats implies it is the only one.
- **`runs/memory.postcard` is ONE path shared by every model.** The transcript
  is replayed into the prompt, so TinyLlama's lion boilerplate ("Felidae …
  powerful body, sharp teeth, and long mane") became Pythia's conversation
  history and came back as "Ursidae … long mane" for a wolf. `:forget` clears
  it and the false claim disappears. Worth keying the file by model.

### The engine as a TOOL (src/tools.rs)

A third arm, and the one that answers "can the model USE LG?". The other two
grade; this one CONSULTS. Prompted by a 1.5B reasoning model spending four
hundred tokens of chain-of-thought on `2 + 2`.

`tools::consult` returns one of two kinds, and the split is the whole design:

- **`Computed`** — the CAS DERIVED it (arithmetic, algebra, calculus, the truth
  of a numeric claim). It IS the answer: the REPL prints it and the model is
  never asked. A paraphrase of an exact result can only lose information.
- **`LookedUp`** — a knowledge base KNOWS it (definition, element, particle,
  synonym set). That is prose, and the model phrases prose better than a
  template, so it goes into the prompt via `Consulted::as_prompt_block` — one
  line, capped at 240 chars, concatenated onto `recall::as_prompt_block`. This
  is grounding, not routing.

Consulted AFTER scoring, never before, so the tool cannot remove a turn from
the agreement tally the crate exists to measure.

`lexi::answer::computed` is the exact half, split out of `answer::answer` and
pinned to agree with it (`computed_tests`). One gate on the lookup half, and it
is narrow: `answer` already recognises its own query frames, so a plain
statement falls through — the single over-firing shape is a BARE content word,
which `answer` defines on sight, and "hello" is a word.

**Making calc an oracle meant fixing three silently WRONG answers first.** A
tool that answers wrongly is worse than no tool, because a computed answer
DISPLACES the model rather than being checked by it. All three were found by
`examples/probe_tools.rs` (12 question/control pairs, both halves printed):

- `derivative of x^2` -> `x^2`. The filler `of` parsed as a variable and it
  differentiated with respect to it. `strip_of`, plus `strip_article` for "THE
  derivative of", gated on a command word following so an article can never go
  missing from an ordinary expression.
- `diff(x^2)` -> `diff*x^2`, `solve(x + 3 = 7)` -> a parser error. Implicit
  multiplication. `split_command` splits at a paren only when the prefix is a
  known command (so `sin(x)` and `f(x)` are untouched) and `strip_wrapping_parens`
  checks balance (so `(x+1)*(x+2)` survives).
- Any prose with an operator and a digit became a product of its own words.
  `parse_expr` now refuses a multi-letter free variable: **an English word is
  not a variable**, every variable in this engine's tests is a single letter,
  and an error is a verdict a caller can route around where junk is not.

Two more came from the ROUTING, not the CAS: `what is the square root of 16`
answered **"Sulfur (S) — element 16"** and `what is x if x + 3 = 7` answered
**Nitrogen**. `answer::science::try_science` falls back to the LAST word of the
phrase, and `elements::get` reads a bare integer as an atomic number. The
fallback now skips numeric and ≤2-char tokens; a whole target that is a number
or a symbol still resolves. The phrases themselves are now computed —
`calc::as_english_call` ("square root of" -> `sqrt(...)`), `calc::is_math_request`
(exported so the NL front end need not keep its own command table, since the
phrase has no operator character to gate on), and an `" if "` split in
`answer::math::try_equation`.

The probe's second table is the useful one: for each phrasing, COMPUTED /
grounded / model. 24/24 route correctly and symmetrically.

### The resolution pass that followed (the important half)

The wave above left 21 mis-tagged words, and fixing them moved the corpus
**+38** — more than any pattern work ever has. `examples/probe_log_tagging.rs`
is the battery; it asserts TAGS, never `is_valid`, and pairs each case with a
control that already tags the word right, which is what separates a missing WORD
from a disambiguation bug. Six causes:

- **`another` and `other` were not in the lexicon at ALL.** Not mis-registered —
  absent, so `detect_noun_form` read both as nouns everywhere they appeared.
  Their controls failed too, which is the signature of a vocabulary gap. Two of
  the commonest determiners in English.
- **A modifier after a copula was taken as the head.** The predicate-adjective
  rule declines when a noun phrase follows (`next_starts_np`), and the
  VerbBe-predicative rule then returned the word's noun reading — so
  "We are poor people." made `poor` the head and stranded `people`. Fixed in the
  second rule, guarded by a degree-adverb exclusion ("is VERY big" cost the
  generated corpus six patterns before that guard went in).
- **A noun/verb homograph closing a noun phrase.** Verbs load first, so `land`,
  `bars`, `counts` are verb-primary; rule 1 demotes them after a NOUN and the
  clause rules demote them before a finite verb, which left three contexts open:
  `Det + (Adj|VerbPast) + X`, `Number + X`, `Preposition + X`. All three require
  a finite verb elsewhere, so a real predicate is never demoted — and
  infinitival `to` is excluded, or "how to drive a car" loses its infinitive.
- **Two errors blocking each other**, three times over. `behind bars`: `behind`
  is adverb-primary and needs a noun phrase to become a preposition, while
  `bars` is verb-primary and needs a preposition to become a noun. Likewise
  `Most resumed` (quantifier waiting on its verb, verb read as an attributive
  participle) and `Louise Little` (each name waiting for the other to be a
  proper noun). Each is fixed by retagging the PAIR together. Expect this shape:
  it is the same one the embedded-wh and quantifier-agreement bugs had.
- **Surnames that are ordinary words.** Every name-run rule gated on `content`,
  which excludes Adverb and Determiner — so `William STILL` and `Louise LITTLE`
  were skipped. Widened to non-function adverbs/determiners/prepositions, plus a
  new rule for a capitalised RUN opening the sentence before a finite verb.
  Its guards are load-bearing: "If I were you…" opens with a capitalised
  conjunction and the always-capitalised pronoun `I`, and promoting those
  destroyed the clause.
- **A do-operator behind a fronted adverb.** The operator was only looked for at
  positions 0 and 1, so one leading adverb lost the rule; and the subject search
  did not accept a determiner. Both fixed, and rule 2b now promotes an
  ADJECTIVE-primary main verb as well as a noun one — `mean` and `kind` are
  adjective-primary, so "What does this mean?" had no verb at all.

Then `patterns/log_august2.rs` (+152) for the shapes those fixes UNCOVERED:
thirteen sentences whose tags were wrong became thirteen honest pattern gaps,
and closing them needed a fronted-adverb/coordinator opener (both OPTIONAL
slots, since they stack), a stranded phrasal particle, and the coordinated
wh-passive that is the log's single commonest row. The battery ends at **0
pattern gaps, 0 leaks, 4 tagging bugs** — the four left are title-case `Born`,
`up` as a particle, `come` as a participle, and `it` after a stranded particle.

Two patterns were DROPPED rather than kept unsatisfiable, and the reasons are
worth knowing: a bare-determiner subject ("What do THESE mean?") cannot be
instantiated because the generator fills a Determiner slot with "the"; and a
plural inner NP in the "that is all X is about" cleft needs the plural be-form.
Raising the ratchet's budget for either would have been the wrong trade.

### A TURN is not a SENTENCE

The REPL now splits every turn with `lexi_test::split_turn` before the engine
sees it, so "I am interested. Where does my name originate?" is two verdicts
rather than one guaranteed reject. Four things about it:

- **The measurement is per SENTENCE, not per turn.** A two-sentence turn is two
  rows in the agreement tally, because a sentence is the unit the engine ruled
  on. Folding them into one row would report an agreement about a string
  neither side was asked to judge.
- **The dangerous half is the turns that DON'T split.** Splitting runs on every
  turn, so a splitter that fragments ordinary input is worse than the bug it
  fixes. `utils::split_sentences` had no abbreviation guard, and
  "Martin Luther King Jr. died in 1968." split into a name and "died in 1968.",
  which is not a sentence — splitting MANUFACTURED a reject where the whole
  input validated. `is_abbreviation` now covers titles/suffixes, single-letter
  initials, and acronyms with internal periods. Tested from both directions
  (`turns.rs::an_ordinary_turn_is_left_exactly_alone`), and the guard was
  verified load-bearing by stubbing it out.
- **The acronym trade is deliberate.** A sentence genuinely ending in one
  ("I live in the U.S. It is big.") is NOT split, because nothing local tells it
  from "the U.S. government". Chosen on frequency; both directions are pinned.
  An ellipsis still splits — its periods are all trailing, with no letter after
  one, which is exactly the test that separates "waited..." from "U.S.".
- **A turn is answered directly only when EVERY sentence was computed.** A
  partial hit ("I am curious. What is 2 + 2?") goes to the model as grounding
  instead, because mixing a derived answer with a generated one in one reply
  leaves the reader unable to tell which half to trust. The wording of that
  prompt line matters: an earlier "use verbatim" read to a 1.5B model as an
  instruction about code and produced a paragraph on writing a Python function.

**The one duplicated rule that is allowed to stay.** `markdown/mod.rs` has its
OWN abbreviation test, and by the time the two were compared the lists had
diverged by twenty entries — the reader kept "Ave." glued while the shell split
it, so the same prose segmented differently depending on which door it came in.
It cannot simply delegate: a dozen examples `#[path]`-include that module, where
`crate::` expands to the EXAMPLE, the same gotcha recorded for `ml::MODEL_PATH`.
So the duplication is made SAFE instead — `markdown::tests::agrees_with_utils`
runs both implementations over a battery and asserts they agree, and a test
module is never compiled for a `#[path]` include, which is what lets it reach
`crate::utils` at all. Add an abbreviation to one list and that test names the
other. This is also why the corpus figures did NOT move: prose_scan reads
through the markdown path, which already handled abbreviations, so the fix
landed on the shell's and lexi_test's segmentation, not the corpus's.

Note that `lg` (the grammar shell) has split multi-sentence input all along —
`validator_cli::validate_input` calls `split_sentences` and prints a per-sentence
verdict. lexi_test was the odd one out.

### The grade-5 benchmark (src/grade5.rs)

The goal "English and logic comparable to a 5th grader" made measurable. Two
item sources in ONE JSONL format, one fresh conversation per item (read the
passage, then ask), scored per SKILL:

- **bAbI** (Weston et al. 2015), 20 tasks, 1k test split — `make babi` fetches
  it from a Hugging Face mirror pinned to one commit and SHA-256-checked (the
  original Facebook/author URLs are dead). Gitignored, like weights.
- **authored items**, `benchmarks/grade5.jsonl` (committed): main idea,
  sequence, cause, inference, word meaning, pronoun reference, comparison,
  syllogism, negation/quantity, word problems. `answer` takes `|`-separated
  alternatives; `distractors` names the wrong answers a hedge would give.

`make grade5` (PER_TASK=50) runs both in ~90 s. Scoring has two guards, and
both were bought with a false number:

- **A hedge fails.** Containing the gold word is not enough; naming another
  answer from the task (or an item's distractors) fails the item.
- **The CONTROL: the same question with NO passage.** A pass that the bare
  question also earns is reported as `blind`, not passed. Without it, bAbI
  counting scored 24/50 on Lexi's refusal "I can't answer that ONE", and word
  meaning 4/5 on dictionary definitions that never used the context.

Baseline (2026-12-14): **2/1050 (0.2%)**, 28 blind — `Passage::parse` was
all-or-nothing over five narrow readers, so a bAbI story was answered as one
statement. After the tolerant reader below: **652/1050 (62.1%)**, bAbI tasks
1-3 and 5-14 at 100%, ~10 s. After kinds (deduction/induction, below):
**751/1050 (71.5%)**, 15/30 skills solved; task 15 at 100%, task 16 at 98%.
After orderings (below): on the FULL 1000-per-task split (`make grade5
PER_TASK=1000`, ~70 s) **16977/20050 (84.7%)**, 17/20 bAbI tasks at >=95%.
After the compass map (below): **18977/20050 (94.6%)**, 19/20 bAbI tasks at
>=95%. After motives (below): **19977/20050 (99.6%)** — ALL 20 bAbI tasks at
>=95%, 18 of them at 100%. After the prose reader (below): **20001/20050
(99.8%)**, 24/30 skills solved — reading cause, inference, main idea and
sequence 5/5, pronoun reference 4/5. After the logic readers (below):
**20018/20050 (99.8%), 28/30 skills** — comparison, syllogism, negation and
quantity, and word problems all 5/5. Left: word meaning, re-authored as 12
items on unknown words (0/12, see below), and the one ambiguous pronoun.

**Word meaning uses words the dictionary does NOT know.** The first five
items (famished, fragile, …) were unearnable: the dictionary already held
every gold word, so the bare question passed and the control marked them
blind. They were replaced by twelve items whose word Lexi cannot define —
found with `examples/probe_unknown_words.rs`, which asks the blind question
for a word list. Of 159 grade-level and rarer words, only 16 had no entry
(petrichor, knackered, chuffed, gobsmacked, …): the 100k import covers
ordinary vocabulary. About 15 more are PLACEHOLDER entries ("kerfuffle — a
thing or concept: a kerfuffle", "gormless — having the quality of being
gormless") — an entry with no meaning, which is a dictionary-quality defect
in its own right and still unearnable blind. The items mix definition,
synonym, contrast and consequence clues; each item's distractors are words
of ITS OWN passage, so echoing the passage fails.
`grade5::tests::word_meaning_items_cannot_be_passed_by_echoing_the_passage`
pins that for every item. Baseline: 0/12, 0 blind. After the context-clue
reader (below): 11/12, 0 blind; whippersnapper needs a NAMING clue ("called
her grandson a young X") that no clue kind covers, and stays unanswered.

### The context-clue reader (reading/clues.rs)

What an unknown word means, from the passage — five kinds, most explicit
first: DEFINITION (appositive "the petrichor, the fresh, earthy smell that…",
brackets, "which means"), SYNONYM ("tuckered out, or very tired"; a
participle restating it), RESTATEMENT (a short "S was X." whose next
sentence says it again), CONSEQUENCE (a sign of a state from `signs.rs`:
"so knackered that he fell asleep"), CONTRAST (the thesaurus antonym of the
word set against it with "but"). Stated is plain ("It means …"), inferred is
"Probably …". Pinned on INVENTED words in `tests/word_clues.rs`, every kind
and guard stub-verified. Rules worth keeping:

- **The dictionary outranks the context.** It answers only when
  `Lexicon::has_meaning` is false — no entry, or only a bulk PLACEHOLDER
  gloss. `thesaurus::is_placeholder_gloss` compares against the generators
  themselves; the two older checks in lexi tested a noun prefix only and
  missed every adjective placeholder.
- **A noun is described by what FOLLOWS it.** "Grandma laughed and called
  her grandson a whippersnapper": the laugh is Grandma's, and reading it
  made the word "happiness". A state word's subject is the sentence's, so
  for an adjective the whole sentence counts.
- **The longest matched sign wins**: "cannot buy a snack" is no money
  ("cannot buy") before it is hunger ("snack").
- **The reply is the meaning only**; the clue and the passage's words go in
  the evidence ("why?"), because they are the wrong answers.

Engine work it needed, tag-tested in `validator_constraints.rs`:
- **0-link**: a linking verb's complement is a predicate adjective. "They
  felt cozy/calm/warm", "tasted sour" took verb or noun readings (verbs load
  first); "seemed calm" worked only because seemed has no object reading.
  Not when an object follows ("felt the cloth"), and not for a plain
  noun/adjective with no verb reading ("felt silk") — UNLESS a degree adverb
  intervenes ("was so cranky"), which rules an object out; with one, the
  copula counts too.
- **The thesaurus adjective gap-filler** (`adjectives::
  load_thesaurus_gap_adjectives`), the twin of the noun one: 1,436 thesaurus
  adjectives had no Adjective reading — 680 tagged noun-only (cranky,
  pallid), 336 not in the lexicon AT ALL (vulgar, unpopular: unknown words,
  which block validation). 1,072 gain an EXTRA reading; participles and
  adverbs (troubled, overnight) are deliberately not filled — asked of the
  DYNAMIC detector too, since regular -ed/-ing forms are never registered
  and filling "learned" made "She learned the song." verbless — since the
  participle rules already read them and a competing reading on ~340 verb
  forms would move verb analysis far beyond this gap. `LEXI_ADJ_GAPS=1`
  lists them. The corpus could not be re-measured here — measure it.
Task 5's two misses at full scale are dataset ambiguity — Bill gave Mary the
football AND then the apple; Lexi names the latest, bAbI's gold the earlier.
`examples/probe_world.rs` asks one question of one passage; with
`LEXI_WORLD_TRACE=1` it prints each sentence read or SKIPPED and the world
model at the question, which is how every miss below was found.

### The tolerant reader (crates/lexi/src/answer/reading/world.rs)

A world model — who is where, who holds what, who gave what to whom, in STORY
time — applied one sentence at a time. Four things about it:

- **An unread sentence is skipped, not fatal.** The passage is claimed only
  when ≥2 sentences and at least HALF were understood and someone is in it;
  first-person sentences are never read, so "I went to the store. I bought
  milk." stays chat. Both directions are pinned in `tests/world_reading.rs`,
  each verified to fail with its feature stubbed.
- **Who did what comes from the engine's ROLES (`details.clauses`), not
  string prefixes**, and verb classes (move/take/drop/give) are seed verbs
  widened one hop through the thesaurus. The reader repairs the role analysis
  only where it is known to fall short — a coordinated subject keeps only its
  last conjunct, a phrasal particle ("picked UP the milk") arrives as a
  preposition, negation/disjunction are not on the clause, and the double
  object ("handed Jeff the football") loses the thing. Each is a candidate
  engine fix; `examples/probe_roles_reading.rs` (lexi) prints the clauses.
- **`Passage` is a specialised reader PLUS the world model, not one or the
  other.** The old readers each claim some stories and have a few question
  frames; a story `Locations` claimed was unanswerable for "how many" or "what
  did Fred give". A question now goes to the specialised reader first and
  falls back to the world model.
- **Answer only what was asked.** "Fred gave the football to Jeff." for "Who
  gave the football?" names a second person, and the scorer correctly fails
  it as a hedge. The sentence belongs in the EVIDENCE, not the reply.

Two ENGINE gaps it found, both fixed: `journey` was absent as a verb (only in
synonym lists), and British doubled-l pasts (`travelled`, `cancelled`) were
never registered, so the name rule — which reads the following word's
REGISTERED types — tagged "BILL travelled" as a verb while "Bill traveled"
was fine (`verbs::rules::british_doubled_l`).

**Kinds: deduction and induction (tasks 15/16).** Copular sentences are
recorded as kind links ("Winona is a sheep", "Cats are mammals"), traits
("Bernhard is white", "Swans are white") and RELATIONS stored generically as
adjective + preposition ("Sheep are afraid of wolves" -> `afraid of`), so
"fond of" or "allergic to" need no code. An answer tries the individual's own
fact, then DEDUCTION up the kind chain (stated as fact, every link in the
evidence), then — for traits only — INDUCTION from another member of the same
kind, which is said as "probably" and names the member it rests on. A white
FROG is never evidence about a swan, and a negated copula ("Winona is not a
wolf") is skipped rather than recorded backwards; both pinned with controls.
Which trait a question asks for comes from the engine's semantic-field map
(`get_semantic_field(adj) == Color`), so no colour list lives in Lexi.

The single task-16 miss is a DISAGREEMENT, not a bug, and was left on
purpose: two rhinos are white and one green, Lexi says "probably white"
(majority), bAbI's gold is "green" (the most recent). Do not tune induction
to recency to win it.

That work found a whole false-reject CLASS in the engine: **every plural use
of an invariant noun as a subject rejected** — "Sheep are afraid of mice.",
"Fish swim in the river.", "The sheep are white." — while the singular twins
passed. Rule 0-pn2b' lets the verb decide when no determiner does. It reads
`nouns::INVARIANT_NOUNS`, split out of `NO_REGULAR_PLURAL` because the rest
of that list must NOT pluralise ("The news are good" still rejects). The
split briefly let "sheeps" be generated again, caught only by a unit test in
nouns/rules.rs: anything reading the old constant must go through
`takes_no_regular_plural`. `Lexicon::singular_of` (mice -> mouse) accepts a
regular stem only if it is a registered noun that pluralises back.

**Orderings (tasks 17/18).** Left/right, above/below, every comparative pair
in `comparisons::FORMS`, and "fits inside" (the size axis read downwards, so
it chains with "bigger than") are recorded in `lexicon_logos::rankings` — the
same transitive, evidence-carrying ranking the comparisons reader uses, not a
second closure. A No is EARNED from the reverse chain; with no chain either
way the reply is "I don't know". Read from the WORDS against a closed phrase
table, not the roles: "to the left of" and "the box of chocolates" span words
the clause splits across obliques. Gotcha that cost a run: `bare` strips only a
lowercase article, so the sentence-initial "The triangle" was recorded with
its article and never met "triangle" in the question.

**The grid reading is an ASSUMPTION and the reply says so.** bAbI 17 treats
"the red square is below the blue square" as DIRECTLY below (same column), so
a horizontal fact about one transfers to the other. English does not promise
that; a child picturing the scene assumes it. Answers resting on an alignment
end "— assuming the shapes are lined up in a grid"; answers from a direct
chain never do (pinned both ways). Same column/row answers No to left/right.

The task-17/18 questions exposed engine gaps, all fixed with tests in
`validator_constraints.rs`:

- **"Is the dog big?" REJECTED** — every inverted copular question with a
  noun-phrase subject, a PP complement or a predicate nominal had no pattern;
  only `[VerbBe, PronounSubj, Adjective]` existed. `patterns/polar_copula.rs`
  composes one `NounPhrase` subject (plain or coordinated) with seven
  complements. Slot patterns cannot enforce agreement, so
  `check_inverted_copula_agreement` runs on questions — and it also closed
  three PRE-EXISTING leaks ("Is they big?", "Are he big?", "Was they
  happy?"). Silent on invariant nouns, "or", and possessives; "and" is plural.
- `were` sat in the regular verb list, so "Were the boys happy?" read as an
  imperative. `left` had no noun sense, so "to the left of" put a past verb
  after `the`. `sphere` was a noun in `thesaurus/concrete.rs`, but the gap
  filler read only `thesaurus::nouns`; it now also takes concrete nouns known
  ONLY as verbs — seven words. Taken whole, that file would have handed
  irregular plurals a singular reading and colour words a noun one.
- Rule 2b promoted the subject's own HEAD: "Did the MAN hit the ball?" read
  `man` as the verb. Promotion now starts after a determiner subject's head —
  except when nothing follows it ("What does THIS mean?", a regression caught
  on the way). The main verb after a do-operator is BASE, so invariant pasts
  (put, fit, hit) are retagged.
- Giving `left` a noun reading made "Left hands moved quickly." a compound;
  0-modfr now also accepts a noun-tagged opener that has past AND adjective
  readings. Found by `august_log_resolution_fixes`, which is why it exists.

FIXED since (see the small-talk section): "Did he walked?" validated (it
rode `inv_cond_had_*`, the "Had he walked" inversion); "Does it take long?"
(`long` tagged VerbBase), "Did he put it in the box?" and "Did the old man hit
the ball?" rejected. Gotcha: a worktree built into the SAME target dir
overwrote the uplifted example binaries, and cargo then ran stale HEAD code
from the working tree — use a separate CARGO_TARGET_DIR for a worktree.

**The compass map (tasks 4/19) is ADJACENCY, not an ordering**, and is kept
apart from `orders` for that reason: "the hallway is west of the bedroom; the
bedroom is west of the kitchen" makes the BEDROOM what is west of the
kitchen, where a transitive order would also say hallway. Each edge is
walkable both ways; a route is a breadth-first SHORTEST path, replied in
walking order ("Go north, then east."). The scorer compares answer words as a
SET, so "east north" would pass for "north east" — `routes_are_walked_in_order`
is what holds the order. A polar "Is A north of B?" is Yes on the stated edge,
No when B's north side holds something else (one neighbour per side), and
otherwise "I don't know".

Engine, for the same questions: `0-compass` reads north/south/east/west before
"of" as the predicate adjective unless a determiner precedes it ("the north of
England"); `patterns/compass_questions.rs` adds the wh-subject, stranded-
preposition and two-PP how-question frames; `wh_be_np` closed "Where are the
dogs?" (only the singular wh-be-NP shapes existed). The fronted-operator
agreement check now reads an operator AFTER a wh-word and do/does as well —
the new frames let "How does you go…" and "What are the bathroom east of?"
through until it did.

**Motives (task 20) need knowledge no passage states** — that a thirsty
person wants a drink and drinks are kept in the kitchen. `answer/needs.rs`
holds it as a four-row table (need -> act -> things -> place), commonsense
rather than co-occurrence mined from bAbI. What SERVES a need comes from the
engine's TAXONOMY (milk is_a beverage, apple is_a food; `nightclothes` was
added over pajamas, using the thesaurus's own synonym so no word is new), so
"Why did Jason take the milk?" for a HUNGRY Jason is "I don't know", never a
guessed motive; likewise a need whose place does not fit the trip. "Where
will X go?" is a guess about a choice and is HEDGED ("Probably to the
kitchen."); the need and the commonsense step are the evidence, which "why?"
shows. Two readers use the table: the world reader for a story, and
`thinking` for a need told in ONE sentence — "Jason is thirsty." alone is a
fact for memory, never a passage, and 9% of task 20 is exactly that.

Two engine bugs it found, both fixed with tag tests:
- **Given names in the bulk import.** `antoine`, `anton`, `antonio`,
  `antoinette`, `antony`, `anselm`, `anselmo` were registered as COMMON nouns
  by the 100k dictionary wave, so "Antoine is bored." was a statement about a
  kind of thing. Moved to `names::GIVEN_NAMES`. The residue was far larger —
  see "Census given names" below.
- **"Then John left." made `then` a first name.** The name-adjacency and
  name-run rules admit non-function adverbs (for surnames like Still), and
  position 0's capital is the sentence's. A position-0 adverb now joins a
  name only if it is a registered name itself — so "Still John waited."
  keeps the surname reading, a deliberate trade.

**Census given names (names/census.rs).** The bulk import's dictionary
lists given names in lowercase, so ~1,480 of its 100k words are given names
in the 1990 US Census lists (public domain; fetched once, not vendored):
`nora`, `chris`, `carlo` — which made "Carlos" its PLURAL, so "Carlos gave
Mia a book" read a plural subject. They are NOT removed from the bulk list:
no filter here separates them from real words that are also names (else,
lady, angel, mercy, destiny) — cracklib is a password list full of names,
and the thesaurus covers too little of the bulk tail. Instead they get an
ADDED ProperNoun reading (`load_names` never makes it primary), and ~95
ordinary words were excluded by hand under the `HOMOGRAPH_NAMES` rule. Plus
21 census names the lexicon DERIVES as plurals of bulk words (carlos, doris,
jules). Separately, `CENSUS_ALL` registers every census name that NOTHING
else claimed, run last in `load_all` — safe by construction, and it matters:
an unregistered name ("Mia") counts as an UNKNOWN, and several validator
routes (`trailing_subordination` among them) refuse any sentence with one,
so "Carlos gave Mia a book because she liked to read." rejected while "He
gave her a book because…" passed. The corpus could not be re-measured (the
`history_files` repo is not on this machine) — measure it when it is.

**`else` was a bulk NOUN**, so "Nobody else came." and "Who else came?"
rejected; it is a connective adverb now. A wh-word + else is judged as the
question without it (`wh_else`, accept-only), and the fronted-operator
agreement check steps over it — the peel let "What else do she want?"
through until it did. That check also now judges a bare operator + subject
("Who else are he?", "Are he?"); it used to need a complement after.

### The prose reader (crates/lexi/src/answer/reading/prose.rs)

For PROSE, not templates: a passage becomes EVENTS in telling order. Each
sentence is split at commas and connectives (because, so, until, when, and +
clause or verb), and each piece is tagged ALONE — the role analysis folds
"until it climbed a tree" into a preposition phrase, and a comma-separated
"Without bees," into nothing. Questions: who (pronoun), what did X do
after/before, what did X V first/last, when, why, polar inference, main idea.
`examples/probe_prose.rs` (lexi_test) with `LEXI_PROSE_TRACE=1` prints every
event, its subject and resolved referent — how every miss here was found.

**A turn is remembered even when it is not a passage.** One sentence is never
a passage ("Carlos gave Mia a book because she liked to read." is a chat
statement), so `Context::said` keeps the last unclaimed statement and a
question falls back to the prose reader over it. A claimed passage also falls
back to prose after its specialised reader and the world model.

Design rules, each pinned by `tests/prose_reading.rs` on HELD-OUT passages
(the benchmark has five items a skill — too few to trust) and each verified
load-bearing by stubbing:

- **Pronouns resolve by AGREEMENT** — number, gender (`lexicon::gender`),
  animacy. Two preferences only, both defaults of English: he/she prefer a
  person to an animal, and ACROSS a sentence boundary a subject pronoun
  continues the last subject. Within one sentence nothing breaks a tie: "the
  dog chased the cat until it climbed a tree" needs knowing what climbs, and
  the reply says it cannot tell (the benchmark's one reading miss, kept).
- **A stated "because" is said plainly; an inferred cause is "probably"**:
  without one, a short narrative's FIRST event is read as the root cause, the
  chain is the evidence, and the first event itself has no answer.
- **Inference signs live in `answer/signs.rs`** (cold: mittens, breath, …;
  tired: yawned, …), like `needs`. Yes needs a sign; No needs a sign of the
  CONTRARY; no sign is not a No. Several states can match one question
  ("full" is hungry's contrary, "energy" tired's) — the one with a sign wins.
- **Main idea = the first sentence's subject IF the passage returns to it**,
  by name or pronoun; a person's main idea is what they did.
- **A question's clause is tagged as a fragment, so its tagging is not
  trusted**: every split at a verb-capable word is tried against the events
  ("did the LEAVES turn" reads leaves as a verb), and every auxiliary step is
  a verb candidate ("was bored" is be + adjective in the passage, bore in the
  question).

Engine work it needed, with tag tests in `validator_constraints.rs`:
- `lexicon::gender` — a closed list of gendered nouns (generic ones like
  actor, host, lion stay unmarked) plus `names::name_gender` from the census
  lists at a 10:1 FREQUENCY ratio: the female list carries male names at tiny
  frequencies (Carlos 0.001 vs 0.229), so by membership Carlos had no gender.
- `roles::verb_lemma` exposed for readers that segment clauses themselves.
- **0-plsubj**: "Bees visit flowers." read the compound "bees visit" with
  `flowers` its verb (and "The bee visits flowers." likewise). An ANIMATE
  subject + agreeing noun/verb homograph + noun/verb homograph is a clause.
  The animacy gate is load-bearing: "the arms race starts" and "the sales
  team meets" are real compounds with plural modifiers.
- Open, found on the way, pre-existing: "Sports cars race." and "The dog food
  smells." reject; "The bee visit flowers." validates through the compound.

### The logic readers (reading/logic.rs, reading/quantities.rs)

**Quantifiers and syllogisms.** Each sentence becomes a claim about a
PREDICATE (verb lemma + complement): a RULE (all/every/each, or no/none as a
negative rule), SOME, NOT ALL, MEMBERSHIP ("a robin is a bird"), or a FACT
about one individual. Answers follow the square of opposition, and a No is
earned as everywhere: a negative rule, a counterexample, a negated fact, or
modus tollens against a fact that CONTRADICTS the rule ("three sides" vs
"four sides" — a count is one value). Pinned controls: a non-member gets no
answer from the rule; "this shape has three sides" does NOT make it a square
(affirming the consequent); "some are burnt" does NOT answer "are all burnt?"
— only "the rest are fine" or "not all" does.

- **Predicates are normalised so two phrasings meet**: has/have/had fold to
  one lemma; possession verbs (have, wear, carry, hold) and "with" are one
  predicate, so "was wearing a hat" and "without a hat" are each other's
  negation. An -ing form is traced back to its base, because the lexicon
  derives participles on the fly and does not register them.
- **A word right after a determiner or preposition is never the verb**
  ("every player on the TEAM wears", "this SHAPE has"): noun/verb homographs
  are everywhere, and the first verb-capable word is wrong for any
  subject with a PP. A question's kind/predicate split is not trusted to the
  tags at all — every split is tried against the claims ("are all fruits
  SWEET": sweet is also a noun).
- **Logic answers AFTER the world model**, which reads story time: bAbI 9
  fell 100% -> 90% with logic first, because "Mary is in the hallway. Mary
  journeyed to the kitchen." is two facts to a timeless reader.

**Word problems** keep a LEDGER of counts per (owner, unit), the owner ""
being a pool nobody holds ("There are 4 boxes", "cut into 8 slices"). Verbs
act on it through a small table (give/eat/lose take away, get/buy/find add,
have/hold state, sit/stand/ride occupy — commonsense like `needs`), a count
may be RELATIVE ("3 more marbles than Lee") or a PRODUCT ("each box holds
6"), resolved when asked. Two rules:

- **The reply is the bare number** and the working goes to "why?"
  ("12 - 5 = 7"). The passage's own numbers are the wrong answers a careless
  reader gives, and the scorer fails a reply naming them as a hedge.
- **An unstated count is not zero.** "Ann gave 3 cards to Bo" changes Bo's
  count only if Bo's count was given; otherwise Bo is unanswerable, not 3.

Both readers also answer the `said` fallback, so a ONE-sentence statement
("None of the students were absent.") is still asked about.
`LEXI_LOGIC_TRACE=1` / `LEXI_QUANTITY_TRACE=1` print the claims and ledger.
Held-out battery with controls: `tests/logic_reading.rs`, each mechanism
stub-verified.

One SCORER fix: "how many" answers are judged on the leading word, like
yes/no. Lexi's refusal "I can't answer that ONE" was scoring 24 blind passes
on counting — the same false positive the control was added for, one layer
further in.

## crates/lexicon_enkyklios — Prolog knowledge, PULLED not injected

A FOURTH crate: Scryer Prolog embedded in-process (`Machine`, not a subprocess,
not stdout scraping), holding a zoology pack of ~399 predicates under
`knowledge/zoology/`. `crates/lexi_test/src/enkyklios.rs` is the bridge and
`tools::consult_dynamic_kb` compiles a question into a query.

**The architecture is PULL, and it must stay that way.** The knowledge base is
never dumped into the prompt. A turn asks one narrow question and only the
matched fact reaches the model — one line, capped at 240 chars, via
`Consulted::as_prompt_block`. The 399 predicate signatures stay in-process. This
is the same `LookedUp` grounding path as the dictionary, not a routing decision.

**No domain word is compiled into Rust.** Enkyklios discovers the pack's
entrypoint; the bridge matches question words against the predicate names the
pack REPORTS. Adding a chemistry pack beside zoology needs no Rust change. Keep
it that way — a hard-coded predicate table is the thing this design exists to
avoid.

Four defects sat between "wired" and "answers a question", and the shape is
worth remembering: **the plumbing was fine and had never been asked for a
fact.** `examples/probe_enkyklios.rs` is the battery — discovery, then nine
question/answer rows.

- **`CwdGuard` moved the process before paths were resolved.** Scryer's
  `use_module/1` is CWD-relative, so loading chdirs into the pack — but
  `find_entrypoint` then ran with a RELATIVE dir that now resolved against the
  pack. Same directory: absolute loaded 399 predicates, relative reported "no
  entrypoint". `from_directory` canonicalizes first.
- **The pack root stopped loading when entrypoints moved into `zoology/`.**
  Nothing followed the restructure, and `lexi_test`'s own test went red on main.
  `find_packs` now treats a root holding no entrypoint as a CONTAINER and looks
  one level down — deliberately one, since descending arbitrarily would start
  executing unrelated Prolog that merely sits under the root.
- **Discovery only searched `<base>/knowledge`,** but the pack ships inside a
  sibling crate, so an unaided run always printed "Enkyklios: unavailable". It
  now sweeps `crates/*/knowledge` (a glob, not a crate name) and tests each with
  `lexicon_enkyklios::holds_knowledge_pack`, so "what is an entrypoint" is
  defined ONCE. Keeping a private copy of that rule is what let discovery drift
  out of sync with the pack in the first place.
- **Predicate choice took the first ALPHABETICAL match.** "How much does a lion
  weigh" answered `birth_weight_kg = 1.5` instead of `weight_kg = 190`, and
  conservation status returned the AUTHORITY (IUCN) rather than the status (EN).
  `relation_score` ranks instead, preferring the unqualified predicate.

**A wrong fact is worse than no fact here, and the reason is structural:** a
`LookedUp` answer is presented to the model as true, so it displaces doubt
rather than inviting it. Two bugs of exactly that shape were found and both are
pinned:

- **Never match a relation on a bare SUBSTRING.** A `contains` band answered
  "what does a lion eat" with `threats = habitat_loss` — because "thr-EAT-s"
  contains "eat". The band is gone; silence is the correct answer there.
- **Subject matching is part-wise for the same reason,** or `lion` pulls facts
  about `dandelion` (`names_the_same_thing`).

**The pack keys facts on species; questions name genera.** `elephant` and
`python` are not atoms — `african_elephant` and `ball_python` are.
`resolve_subject` handles this with a SECOND pull (ask Prolog which subjects the
predicate holds of) rather than a Rust synonym table needing an edit per
species. The answer names the RESOLVED subject ("african elephant:
lifespan_years = 70"), because a fact whose subject was silently swapped is one
the reader cannot check.

**The engine's own thesaurus rephrases a relation, but only as a FALLBACK.**
"How fast is a cheetah" has to reach `speed_kmh`, and `fast` is a synonym of
`speedy`. Tried second, never first: a synonym is weaker evidence than the word
actually asked, and `lookup` merges senses, so "fast" also drags in the fasting
verb. Capped at `MAX_SYNONYMS`.

Battery 9/9. The last miss was "what does a lion eat": nothing led from `eat`
to `diet`, so `diet_type`/`diet_item` were unreachable. Fixed in the engine's
thesaurus with `thesaurus::noun_forms` — a ONE-WAY verb -> noun edge (`eat` ->
diet, `weigh` -> weight, mass), tried BEFORE synonyms by `synonyms_for`. It is
deliberately not a synonym: `lookup`'s synonym lists are what Lexi reports as
synonyms, and "diet" does not mean "eat" (same reason hypernyms stay out of
`syn()`). Only list nouns that answer the verb's question — `eat` does not
list `food`, which reaches `daily_food_kg`, a quantity. Matching on definition
text was rejected as the fix: it fires on common words and buys back exactly
the wrong facts the substring band was removed for.

**A relation answer reports EVERY value.** `diet_item(lion, _)` holds six
times and `habitat_type(ball_python, _)` three; the bridge used to report the
first solution, which tells the model a lion eats only zebra. Values are now
deduplicated and joined in solution order. Pinned, with both changes
verified load-bearing by stubbing, in `crates/lexi_test/tests/knowledge_answers.rs`.

Gotcha: `KnowledgeBase` is `!Send`/`!Sync` (Scryer's `Machine` holds thread-
unsafe state) — one owning thread or a channel, never `Arc<Mutex<_>>`. And
`from_directory` moves the PROCESS working directory, so no other thread may do
relative-path I/O while it loads. Loads among THEMSELVES are serialised by
`CWD_LOCK` (held by `CwdGuard`): before it, two loads on two threads moved the
directory under each other, which surfaced as lexi_test's unit tests — each
loads the pack — failing one at a time, at random, a different test each run.
`tests/concurrent_loads.rs` fails 3/3 with the lock stubbed out.

### The SECOND pack (knowledge/anatomy) — the pack boundary is not a namespace

`knowledge/` now holds `anatomy` beside `zoology`, which is the first real test
of the multi-pack path: everything about it was written when one pack existed.
Anatomy is deliberately a different SHAPE of domain — zoology is a taxonomy
organised by is-a, anatomy is a **mereology** organised by part-of, with a
transitive `within/2` over an acyclic `subpart_of/2`. Discovery, loading and
the interface filter all needed **no Rust change**, as designed.

**Two packs share ONE flat predicate space.** Each is consulted under its own
Prolog module name, which looks like isolation, but callers query with a bare
goal naming no module. So two packs defining a name either share it or destroy
each other's clauses — silently, no visible warning. Which one happens is not
what you would guess (`examples/probe_collision_matrix.rs`):

    clauses live in         multifile      no multifile
    the entrypoint          LOST           LOST
    a use_module'd file     additive       LOST

So **`multifile` alone is not enough** — the entrypoint is the file consulted
under the module name, and a predicate defined inside a module cannot accumulate
with another pack's however it is declared. Both rules together: facts go in
imported files, and anything shared is declared `multifile`. `common_name/2` is
shared with zoology ON PURPOSE and correctly answers for both a lion and a
heart; `length_cm/2` turned out to be shared by accident (anatomy bones,
zoology spiders) and is fine for the same reason.

`KnowledgeBase::shared_predicates()` reports every shared name and grades it;
`unguarded_collisions()` returns the lossy ones. **A non-empty result is a
load-time defect, not a warning** — the clauses are gone before any query runs,
so nothing downstream can detect it. Pinned by
`the_shipped_packs_do_not_destroy_each_others_clauses`, with the failing
direction pinned separately on synthetic packs, because the shipped root is
clean and a detector that always returned nothing would pass the first test.

**The anatomy pack's first draft collided on its FRONT END, not its facts** —
`main/0`, `command_loop/0`, `print_welcome/0`, `handle_command/1`,
`display_profile/1`, `print_list/1`, six of six. Scryer printed "overwriting
print_welcome/0" and discarded a copy of each. Hence everything in
`anatomy/main.pl` is prefixed `anatomy_`. The rule to carry forward: **share a
knowledge name when the packs mean the same thing by it, namespace everything
else** — and a pack's private machinery is always "everything else".

The interface filter passed its real test: anatomy ships its own REPL of the
same shape, and every predicate of it was withheld the first time it loaded,
by a filter that reads Prolog I/O builtins and has never been shown the word
anatomy.

Batteries: `probe_two_packs.rs` (discovery / isolation / answering / interface /
mereology, with a control on each), `probe_pack_isolation.rs` (the namespace
question on synthetic packs), `probe_collision_matrix.rs` (the table above).

**The packs are NOT an authoritative source** — approximate values assembled by
a non-expert for this experiment, and anatomy especially states a single number
where the honest answer is a range. That matters structurally, not just as a
disclaimer: a `LookedUp` fact is handed to the model as TRUE and displaces
doubt rather than inviting it, so a wrong fact in a pack is worse than a missing
one. Prefer omitting a predicate to guessing its value. Said in the crate README.

### Adding a pack changed no zoology answer (probe_two_domains.rs)

The bridge ranks a question's relation over the predicate list the KB offers.
That list went from zoology's 399 to 436 across two domains, ranked together
with nothing in the ranking aware a pack boundary exists — so the question worth
asking is whether zoology's answers survived. `probe_two_domains.rs` runs the
same ten questions against zoology-alone and zoology+anatomy and diffs them:
**0/10 drifted**. That is a PROPERTY check, not a battery of opinions — adding a
pack cannot change what zoology knows, so any difference is a bug by
construction. Crosstalk is clean too: shared `length_cm` answers correctly for
both a bone and a spider, and a cross-domain nonsense question returns nothing.

**Anatomy exposed one latent bridge bug**, and it is the kind that only shows up
with a second pack: anatomy carries far more derived CATEGORY predicates than
zoology (`long_bone/1`, `vital_organ/1`, `hollow_organ/1`), and one shadowed a
measurement — "How long is a femur?" answered `long_bone is true.` instead of
`length_cm = 48`. The fix is not a better score for `length_cm`: **a magnitude
question cannot be answered by `true`**, so an arity-1 predicate is not a
candidate for a frame asking how much or how long. `extract_question_parts` now
returns a `Wants` (Value / Either) alongside the subject and relation; the
`is a lion a carnivore` frame stays `Either` and still answers from arity 1.
Excluding the boolean also UNBLOCKED the synonym pass, which only runs when the
direct pass finds nothing — with `long_bone` out of the way "long" rephrases to
"lengthy" and reaches `length_cm`. The thesaurus route already worked and was
simply never reached.

Battery 14/14. The last miss was "How much does a heart weigh?"; its paired
control "What is the weight of a heart?" answered `mass_g = 300` because
`weight` has `mass` in its synonym set and `weigh` did not. Closed by the same
`noun_forms` edge as `eat` -> `diet` above, not by a bridge change.

### A knowledge pack contains more than knowledge

**The pack ships its own REPL, and asking it a question hangs the host.**
`knowledge/zoology/main.pl` defines a command-line front end beside the facts:

```prolog
command_loop :- write('> '), read(Command), handle_command(Command).
handle_command(Command) :-                    % the catch-all
    write('Unknown command: '), write(Command), nl, !, command_loop.
```

`handle_command/1` scans **identically to `carnivore/1`** — same shape, same
arity, both plain clause heads — so predicate discovery offered it as something
to ask. `query_succeeds("handle_command(lion).")` enters that loop, `read/1`
returns `end_of_file` at once (the machine's input is an empty string stream),
the catch-all fires again, and it never yields a first answer. Measured: **19.4
GB in ninety seconds, ~130 MB/s, one core pinned.** The growth is Scryer's
in-memory `user_output` buffer accumulating "Unknown command: end_of_file" —
which is also why nothing was ever printed to say so.

Two independent guards now, and they fail in different directions on purpose:

- **`predicates()` returns only what DESCRIBES, not what DOES.**
  `interface_predicates` marks any clause whose body reaches a Prolog **I/O
  builtin** — `write`, `read`, `format`, `assert`, … — and closes transitively,
  because the dispatcher reaches `read/1` only one level down. Domain-free: the
  list is names from the LANGUAGE, so a chemistry pack is classified by the
  same rule and needs no Rust change. On the shipped pack it withholds 13 of
  399 and keeps every zoological fact predicate.
  **The line is not rule-versus-fact** — `animal/1`, `carnivore/1` and
  `warm_blooded/1` are all rules and all good knowledge. `all_predicates()`
  still shows everything, so "why isn't this offered?" is answerable.
- **Every query is bounded** (`INFERENCE_BUDGET`, 1,000,000) via
  `call_with_inference_limit/3` from `library(iso_ext)`, which must be
  imported or it silently raises existence_error and the budget never applies.
  Sized from measurement, not taste: the widest honest query in the pack
  (`is_species(S)`, 1,482 solutions) costs **1,519** inferences, and a runaway
  burns 100k in 14 ms — so it sits ~660x above anything real and still trips in
  ~140 ms. Exceeding it is an `Error::Budget`, never a short result: a
  truncated enumeration is indistinguishable from a complete one, and
  `resolve_subject` reads every solution.

**The one that will bite you: never drop a query iterator mid-flight.**
`query_succeeds` used to take the first answer and return. Under the wrapper
that aborts the process inside Scryer's `unwind_trail` — a panic in a
destructor, so `panic in a destructor during cleanup / non-unwinding panic`,
not catchable. Fixed by `once/1` (removes the choice point rather than
abandoning it) plus draining the iterator into a Vec before inspecting it.
Only bounded queries make draining safe. `budget_tests::
asking_whether_a_many_solution_goal_succeeds_does_not_abort` pins it; a
one-solution goal cannot reproduce it.

**The stream config is pinned, not inherited.** `StreamConfig::in_memory()` is
today's default, but against `stdin` a pack's `read/1` would BLOCK on a
terminal — a hang no inference budget can interrupt, since a blocked goal runs
no inferences — and would eat the user's keystrokes. Stated explicitly in
`PrologEngine::new` so a scryer release cannot change it silently.

Batteries: `examples/probe_unbounded.rs` sweeps every arity-1 predicate for
non-termination one process at a time (found exactly three: `handle_command`,
`print_list`, `print_traits`); `probe_interface_split.rs` prints both sides of
the knowledge/interface line so it can be READ rather than trusted;
`probe_inference_limit.rs` sizes the budget and checks the wrapper is
answer-preserving solution-for-solution.

## A bold LABEL lead-in is two texts (markdown/mod.rs)

The corpus is full of definition lists and infoboxes:

    - **Born:** October 7, 1900, Munich, Kingdom of Bavaria
    - **Legitimized Terror:** Gave judicial cover to Nazi crimes, ...
      * **Mass Murderer:** In Warsaw, he became a direct killer.

The label is a TERM and the prose is its DEFINITION. The reader glued them, so
"Born October 7, 1900, Munich" reached the validator as one sentence — a noun
phrase followed by a predicate, which is a grammatical clause, so it was
ACCEPTED. **997 of them, 543 accepted.** `split_label_leadin` now emits the
label as its own block, exactly as a `#` heading already is.

- **The colon was destroyed before anything could see it.** `inline()` ends with
  `.map(|w| w.trim_matches(':'))`, written to drop the stray colons wrapping a
  `:![image](p):` media embed, and it strips the colon off EVERY word in the
  corpus as a side effect. The label boundary was gone by the time the sentence
  splitter ran, which is why no amount of work on `split_sentences` would have
  found this. Both colon placements occur and both are handled: `**Born:**`
  (1,050 lines) and `**Born**:` (2).
- **The COLON is the whole signal, and the guard.** Without it a bold span is
  ordinary emphasis — "**Important** work followed the war." must stay one
  sentence — and a label with no definition after it is already one block.
  `ordinary_emphasis_is_never_split` pins both.
- **This is what the resolver was being blamed for.** Rules 0-modfr and 0-premod
  were not inventing false accepts; they correctly analyse a noun phrase
  followed by a predicate, and the reader was handing them exactly that. Two
  resolver rules whose only corpus effect is one shape of false accept is
  evidence about the INPUT, not the rules. Worth remembering as a diagnostic:
  when a correct-looking rule keeps producing one wrong shape, suspect the data
  path feeding it.

Measured, and the two figures have to be read together:

    reader sentences   5116 -> 6113   (+997, exactly the glued lines)
    prose_scan pool    3984 -> 4016   (+32 only — it filters short fragments,
                                       so the ~925 new bare labels never enter)
    all-known          3567 -> 3625
    valid              2769 -> 2902   (+133)
    rejected            798 ->  723   (-75)

The valid count rising is NOT the point and should not be quoted as the win.
What happened is that the DEFINITION half now parses on its own where the glued
version could not. The 543 accepted label+value pairs are gone as such; whether
each surviving half is judged correctly is a SEPARATE question, and
"October 7, 1900, Munich, Kingdom of Bavaria" validating is its own matter.

## Segmentation is NOT why the corpus rejects

Asked directly — would a better sentence tokenizer reduce rejects? —
`examples/probe_reject_segmentation.rs` answers it by applying transformations
that change ONLY boundaries and counting the verdicts that flip. On 1,200
all-known sentences with 167 rejects:

    SPLITS      0  (0.0%)   several sentences judged as one
    HEADING     4  (2.4%)   a heading glued to the prose after it
    TRIM       11  (6.6%)   a fragment hanging off one end
    GRAMMAR   152  (91.0%)  boundaries are fine

**SPLITS is zero.** `split_sentences` finds no reject that is really several
valid sentences — the reader never under-segments. That is the answer: a better
tokenizer would not move this number.

And the other two buckets are mostly the PROBE's heuristics, not real faults.
Read the examples before believing them: "States' Rights and the Defense of the
Slave Power" is "repaired" by dropping `States'`, and "In April 1864,
Confederate forces…" by dropping `In` — neither is a segmentation fault, and
the first is a heading that SHOULD reject. The TRIM cases are semicolon
compounds truncated to one clause, and semicolon coordination already works
("The dog barked; the cat slept." validates), so those rejects are about clause
complexity rather than the boundary.

The one genuine gap found: an EM-DASH compound rejects where its semicolon twin
passes ("The man left — the woman stayed."). Small, and a pattern job.

## A dash is punctuation (utils::split_words)

`split_words` stripped `, . ! ? ; : " ' ( )` and left every DASH behind, so
`—`/`–`/`-` tokenized as its own Unknown word. Two costs, and the second was
much the larger:

- "The man left — the woman stayed." rejected while its semicolon twin
  validated, because one mark was stripped and the other was not.
- More importantly, an Unknown token disqualifies a sentence from the
  all-known pool that `prose_scan gaps` measures. The corpus's "vocabulary
  gap" was partly dashes: fixing this took all-known from 81% to **90%** and
  added 212 validated sentences.

Two rules, and both directions are pinned by
`dashes_are_punctuation_but_hyphens_inside_words_are_not`:

- a BARE dash (a token that is nothing but dashes) is punctuation and is
  dropped, like the semicolon it stands in for;
- a GLUED em/en dash SPLITS the token — prose writes "the U.S. Army—the first
  Black man" with no spaces, and one token there leaves two ordinary words
  unrecognisable. A plain HYPHEN never splits: "free-born",
  "nineteenth-century" are single words the resolver reads as compounds.

## Names vs words: what the capital cannot decide

**93 of the 814 registered names (11%) are also ordinary English words** —
`born`, `still`, `little`, `brown`, `parks`, `box`, `bill`, `rose`, `chase`.
Deciding between the two readings is done by a cascade of seven rules in
`resolve_sentence`, all keyed on ONE BIT per token: is it capitalised.
`examples/probe_name_context.rs` measures what that bit can buy (currently
8/10) and, more usefully, WHERE IT IS SILENT:

- **Position 0.** Every sentence capitalises its first word, so the bit says
  nothing there. Rule 0-pn exists for exactly this and reads the following verb.
- **Title case.** Every word carries a capital, so the signal is uniform and
  carries nothing at all. This is where the biggest single family of log
  rejects lived.

Both fixes below replace a capitalisation reading with a SYNTACTIC one, which
is the direction to keep taking:

- **A name run must not swallow the clause's participle.** "When and Where Was
  David Walker Born?" tagged `born` ProperNoun and rejected, while its
  sentence-case twin validated — same words, opposite verdict, decided by a
  capital that means nothing in a heading. 17 rows of `2026-04-08_August.md`
  and 16 of the previous log. The guard is not a title-case detector: a word
  keeps its participle reading when a copula or auxiliary appears EARLIER in
  the clause, because that is a passive or perfect waiting for this word, and a
  name cannot fill that slot. Ordinary runs ("Emmett Till", "Bull Connor",
  "Who Was William **Still**?") are untouched.
- **Agreement arbitrates name vs plural noun.** `parks` carries three readings
  (VerbSg, NounPl, ProperNoun) and "Parks are open on Sunday." picked the name.
  A proper noun is third-person SINGULAR, so it cannot be the subject of a
  plural verb — reading the name there loses the sentence AND manufactures an
  agreement error for the validator to reject. Rule 0-pn now declines when the
  next word is a plural verb and the token has a plural-noun reading.
  "Parks refused to move." is untouched: VerbPast is number-neutral and carries
  no evidence, which is exactly when the name should win.
  **The same guard is needed in the CAPS pass**, which runs first: a later
  rule there (registered name at position 0 before is/was/ARE/were/…, added
  for "Will" and "Rose") promoted `parks` before 0-pn's guard could decline,
  and `planets_and_tom_are_names_where_capitalised` went red the day after it was written.
  A new rule that promotes a name must ask the agreement question too;
  `examples/probe_parks.rs` prints every fact both rules read.

### FIXED: a clause-initial modifier read as the predicate (rule 0-modfr)

The residual above was the same shape from the other side: `Rose petals covered
the path.` tagged `rose` VerbPast, because nothing asked whether the clause
already has a predicate (`covered`) and therefore needs `rose` to be a modifier.
It was a FRAME question, not a capitalisation one, and that is how it was fixed.

**The probe is what showed it was not about names at all.** `Freed slaves built
the church.` and `Enslaved people worked the fields.` are the same shape — and
that is the core vocabulary of these corpora, not a curiosity about flowers.
Rule 0-modfr: a clause-initial VerbPast directly on a noun, with a finite verb
later in the clause, is attributive. Battery: `examples/probe_modifier_frame.rs`
(5 cases, 7 controls, 12/12; it was 5-wrong before the rule).

Three things worth keeping:

- **The determiner twin settles the target tag.** `The freed slaves built the
  church.` has ALWAYS tagged `freed` Adjective — the per-word pass prefers
  Adjective before an NP continuation once a determiner opens the phrase. All
  the rule does is supply that evidence syntactically when no determiner is
  there to carry it, and two sentences differing only by an article must not
  disagree. This is also why the target is Adjective and not NounSg, which is
  what `probe_name_context.rs` used to ask for.
- **Retag UNCONDITIONALLY, not to "whatever other reading the lexicon lists."**
  `freed`, `covered` and `enslaved` have no adjective entry, so a rule gated on
  `has_type(Adjective)` left exactly the commonest words untouched. Routing them
  to their NOUN reading instead is worse than doing nothing: `enslaved` has one
  ("the enslaved"), and taking it turns the modifier into a second head.
- **The corpus moved -2, and the -2 is a PRECISION GAIN.**
  `examples/probe_modfr_impact.rs` attributes it, and the trick is worth reusing:
  select candidates by a test that does NOT depend on the rule being active (the
  opener merely HAVING a past-verb reading), so before/after runs are comparable
  — 195 sentences instead of 3,567, seconds instead of minutes. Three verdicts
  flipped. The two lost are subjectless bullet fragments ("Delivered secret
  speech on homosexuality to SS generals (February 18, 1937)") that were
  validating THROUGH the wrong verb reading and are not sentences. The one
  gained is a false accept: "Legitimized Terror Gave judicial cover to Nazi
  crimes…", a heading glued to the prose under it. Nothing local separates that
  from "Freed slaves built the church", so the rule was NOT contorted around it
  — per the segmentation triage, that splice is the reader's doing.

Do not read the corpus valid count as the quality signal here. It fell while
precision rose; the reject checks and the negative ratchet are what speak to
over-acceptance.

### The sibling one tense over (rule 0-premod)

Same frame, VerbBase instead of VerbPast: a sentence-initial word that is
VERB-primary but also has an ADJECTIVE reading, sitting on a noun, with the
clause's finite verb later. `Brave men arrived.` read as an imperative with
object `men` and stranded the real predicate. Fixed the same way and gated the
same way; battery `examples/probe_bare_premod.rs`.

- **It is not a narrow fix: 14 of 34** tested adjective/verb homographs did this
  — brave, secure, humble, idle, level, round, sound, stable, tame, blunt, dull,
  clear, firm, quiet — and every one ONLY without a determiner. `The brave men
  arrived.` has always worked, which is the same determiner-twin control 0-modfr
  turned on, and the same gap: rule **0-np repairs this shape but is gated on a
  Determiner**, so the bare case had no equivalent.
- **The probe's first frame CONFOUNDED the measurement, and the write-up said so
  wrongly for an hour.** `Brave men fight.` shows `fight` nominalized too, which
  reads exactly like the two-errors-blocking-each-other shape this file warns to
  expect — so it was recorded as one. It is not. `fight` is itself a homograph,
  so the frame MANUFACTURED the second error; `Brave men arrived.` rejects with
  the follower tagged correctly, which proves the opener is the whole fault, and
  fixing the opener alone fixed `fight` too. Choose a frame that cannot confound
  the thing being measured — the same discipline as pairing with a control.

**The "heading splices" were a READER bug, and it is now FIXED.** Both rules
earned their keep on their PROBES while their only corpus effect was false
accepts of one shape: 0-modfr gained "Legitimized Terror Gave judicial cover…",
0-premod gained "Double Joining On April 20, 1932…" and "Mass Murderer In
Warsaw, he became…". Two rules in a row with that signature is not a coincidence
about the resolver — it is evidence about the input. See "A bold LABEL lead-in
is two texts" above.

### Found by talking to it (open)

Real lexi_test sessions surface engine false rejects that no synthetic battery
produced. Both of the shapes recorded here are now FIXED: multi-sentence input
by the turn splitter above, and `Do you know what my name is?` by the
embedded-wh wave below. Add the next one here when a session finds it — this
list has been the most productive source of real bugs in the project.

A ~45-turn session with the `lexi` BINARY (2026-12-15) found eight more, all
FIXED. Battery: `crates/lexi/examples/probe_turns.rs` (whole conversations
against a fresh mind); pinned in `crates/lexi/tests/turns.rs` and
`validator_constraints.rs`, each stub-verified:

- **The binary never split turns** — only lexi_test did. "Hello! My name is
  Sam." and every passage + question typed as ONE turn were judged as one
  string. `answer::reply_to_turn` (answer/turns.rs) peels leading social
  sentences and splits a trailing question from its passage, keeping the
  passage's sentences TOGETHER (a passage is read whole). The last-resort
  reject also judges a multi-sentence statement per sentence and names the one
  that failed.
- **"My name is Sam and I love astronomy."** stored the name "Sam and I love
  astronomy". `recall::split_name_clause` ends a name at a comma or connective;
  the second clause gets the usual `reflect` follow-up.
- **"My cat is called Luna."** was not a naming. `called_name` takes it only
  for a possessive/demonstrative subject and a CAPITALISED name, so "a fern is
  called a plant" stays a class claim.
- **`Mars` was the verb "mar"**, so "Earth is bigger than Mars." rejected.
  `names::PLANETS`, plus rule 0-pn now accepts a VerbSg opener (a finite verb
  directly followed by another cannot be the predicate).
- **`tom` was in `verbs/sublexicon.rs`** (pollution) and had no name reading,
  because census names get one only if they are BULK words and tom came from
  the animal sublexicon. Now in `HOMOGRAPH_NAMES`. Word problems about Tom work.
- **Object relatives with ANY adverbial rejected** — "The book that I read
  quickly/yesterday/in the park was good." The object-gap check appended its
  dummy "it" at the END of the relative ("I read quickly it");
  `object_gap_fillings` also tries right after each verb, but only before an
  adverb or preposition — before an object it would read the resumptive "that
  I read it yesterday" as a double object. Plus rule 0-deictic: yesterday/
  today/tomorrow/tonight right after a non-copular verb is an adverb.
  Pre-existing and still open: "The book that I slept was good." and "The book
  that I read it was good." VALIDATE (no intransitivity check in the gap).
- **No -ly adverb was ever derived** — the adjective gap-filler's comment said
  they were, but `get_type_dynamic` had no such step, so "furiously" and
  "beautifully" were Unknown despite full thesaurus entries.
  `adverbs::detect_ly_adverb` derives them from a registered adjective stem.
- **A name's census gender overrode the text**: "Sam is happy. She smiled."
  had no antecedent for "she", since Sam is in the male list. When nothing
  agrees strictly, a CAPITALISED name's gender yields (prose.rs `agrees_as`);
  a lexical gender ("the man") never does.

A second ~55-turn session (2026-12-15) found thirteen more, all FIXED, in
the same battery and test files:

- **Every coordinated PRONOUN subject rejected** ("He and I went to the
  park.", "You and I are friends.") — the NP-subject collapse to "they"
  admitted only nouns, and the be-agreement check then judged the LAST
  conjunct as the subject. Meanwhile "Me and him went…" VALIDATED as an
  np_fragment. `check_coordinated_object_pronoun_subject` names the case
  error and moves "I" last in its suggestion; it runs even when no pattern
  matched, since that is exactly when the old diagnosis was silent.
- **Imperatives had no to-infinitive and no object + PP**: "Remind me to call
  John tomorrow.", "Ask him to leave.", "Give it to me." all rejected
  (`patterns/imperative_infinitive.rs`, Fragment purpose). It/you resolve as
  PronounSubj, so the frames admit them and the CASE is judged by
  `check_imperative_subject_pronoun_object` ("Ask he to leave" — which older
  patterns had been waving through). Rule 0-inf licenses the infinitive after
  an object-control verb (`is_object_control_verb`).
- **Agreement holes**: "Each of the students have" (`check_partitive_
  agreement`, clause-initial each/one of), "The informations are wrong"
  (`check_uncountable_plural` — the word is UNKNOWN, so the check must run
  with unknowns present), and `data` is invariant, so both "data is" and
  "data are" stand; Lexi's echo keeps the number the user typed.
- `mom`, `mum`, `dad`, `sis`, `bro` were missing from the thesaurus.
- Lexi: "I'm Priya and I work as a nurse" is split and both halves kept
  (occupation stored as `IsA` only when the role is a kind of PERSON in the
  taxonomy, so "I am a bit tired" is not one); "Who is Arjun?" answers from a
  taught name, else admits it — never a placeholder gloss; "What a beautiful
  day it is!" is an exclamation, not a question; "Remind me to X tomorrow"
  schedules on the agenda and "What do I need to do tomorrow?" lists it.
- Reading: "What did Lily plant?" returns the OBJECT, "What happened first?"
  the first event; "3 red balls and 4 blue balls" are two ledger units (the
  modifiers must be ADJECTIVES — "stickers DOES" would otherwise read `does`
  as the head), and "how many balls" sums units sharing the head only when no
  unit matches exactly; "15% of 80" is a calc rewrite; "If x + 5 = 12, what is
  x?" mirrors the "what is x if" split; "Some are tall. Are all tall?" says it
  cannot tell rather than nothing.
- **"My dog drank the music." drew no note**: Sound is neither concrete nor
  abstract. It now notes "'music' is a sound" — gated on the selection's
  fields being MATERIAL, so "composed the music" stays silent — and per the
  rule above it is never called abstract.

A third session (2026-12-16) found three more, all FIXED and stub-verified:

- **A count with its noun left out was DROPPED, and the stale count
  answered.** "Tom has 5 apples. He gives 2 to Ann." read the unit as "to",
  so the change applied to nothing and "How many apples does Tom have?" said
  5. An elided unit ("2 to Ann", "eats 3", "2 of them") is now the owner's
  ONLY unit (else the pool's); with two units it is ambiguous, the owner is
  marked `doubtful`, and the answer is withheld rather than reporting the
  count from before the change. "buys 4 more" with no "than" is an addition.
  Pinned in `tests/logic_reading.rs`.
- **A time word after a LINKING predicate took its noun reading** ("I feel
  sad today."), so the sentence rejected. Rule 0-deictic now also fires one
  word on, after verb + adjective. The past-tense twins had passed only
  through `temp_subj_verbpast_adj_noun`, a pattern authored against the
  noun tag. Battery `examples/probe_linking_time.rs`. "I feel better now."
  was open here and is FIXED (2026-12-17): the fault was `now`, not
  `better` — `now` took its noun reading as an object, which also stopped
  0-link making `better` adjectival ("I feel good now." failed the same
  way). `now` joined the 0-deictic list.
- **"Do you remember me?" denied remembering** — it hit the faculty answer
  ("No — I don't remember across turns"), which was false anyway, since
  memory persists. `Context::about_user` answers it from memory, the
  faculty answer for memory is now Yes, and `rephrase::direct_question`
  inverts `am` ("do you know who I am" -> "who am I"; it produced "who i
  am", which the prose reader then answered with the last statement's
  subject, "My name.").

A fourth session (2026-12-17, two conversations, ~40 turns) found eight,
all FIXED and stub-verified (`tests/turns.rs`, the last eight cases):

- **"I have a dog named Biscuit."** was not a naming — `parse_have_named`
  files it as "my dog" has_name Biscuit (capitalised name only: "a friend
  named after a saint" is no naming). The answer opened lowercase ("your
  dog's name…").
- **A taught name read as its word**: "Biscuit likes to chase squirrels."
  drew "'biscuit' (inanimate) can't 'like'". `sense_objection_in` withholds
  an objection whose faulted word is a taught name written capitalised —
  "The biscuit likes to sing." is still the food.
- **"A gizmo is a KIND OF widget."** filed the category "kind of widget",
  so taught properties never chained. `category_of` strips kind/type/sort
  of. A DIRECT property answer now says Yes ("Yes — widget is small.").
- `smell` was registered only as a NOUN in the engine, so "smelled" was
  Unknown — missing from the alphabetical verb list between smear and smelt.
- "What's your favorite color?" printed the dictionary entry for color;
  "Tell me a joke." was "a valid statement".
- "Can you help me with some math? What is …?" answered the request and
  dropped the question (a help request is now peeled like a greeting);
  "If I have 12 apples and give 5 …, how many do I have left?" is rewritten
  into a passage + question; a question with NO unit takes the owner's only
  unit, and an unnamed "she" asks the pool. That exposed a reader bug: "4
  blue CARDS" was dropped as a second count because `cards` is also a verb
  — and with one unit left the fallback answered a confident wrong number.
- "Is this sentence correct: …?" judges the quoted sentence.
- Reminders echoed "call MY mom"; "Had I known, I would have come." was
  read as a question; "Do you remember my name?" got a generic Yes.

A fifth session (2026-12-17, branch `lexi-conversation-fixes`) found
these, all FIXED and stub-verified (`tests/turns.rs`, last ten cases;
`validator_constraints.rs`, the last five tests):

- **Engine.** "I could have done better." rejected — `better` took its verb
  reading (rule 0-better: clause-final better/worse after a verb is the
  adverb, after be/a linking verb the adjective; "had better" untouched).
  "She drinks cold water." rejected while "She drinks water." passed:
  adjective + bare SINGULAR object had no frame (the plural twin did;
  `log_august.rs` `_adj_nounsg`). "Give me a synonym for big." had no frame
  (`imp_dat_*` in imperative_infinitive.rs: double object + PP/adverb).
- **A homograph object took its verb reading** ("erupts rock and gas",
  "bought milk and bread"): rule 0-vobj makes it the noun when the object
  ENDS there, never after a verb taking a bare verb (did eat, let go).
  Pure vocabulary on the way: `molten` and `lava` sat in the verb list,
  and the irregular table gave "molten" as melt's past; and `noun_form`
  read every -s noun as PLURAL, so `gas`/`bus` were NounPl — it now asks
  the lexicon first. Lexi's description of a volcano was refused by all
  of it, which is how it surfaced — a consultation is a probe.
- **Errors named**: "Me and my friends played soccer." VALIDATED (the
  coordinated-pronoun check needed one-word conjuncts;
  `check_coordinated_object_pronoun_np`); "would of", their/there for
  they're, and an invented past ("goed" -> "the past of go is went",
  `verbs::correct_invented_past`) now say what is wrong.
- **`rephrase::direct_question` split a wh-PHRASE**: "do you know what
  time it is" became "what is time it". The word after what/which/how
  joins it unless it opens the subject (a determiner or pronoun).
- Lexi: "Hey Lexi, I'm Marcus." lost the name (a comma greeting is now
  peeled); "I'm a teacher and I live in Chicago" lost both (an occupation
  intro splits like a name one, and self-descriptions are answered one by
  one rather than read as a passage — narration still is one); "My sister
  Elena is a doctor." filed a subject nobody asks about
  (`split_appositive_name`); "Why do you think…?" got the faculty "No — I
  don't think"; quoted mentions ('What does "x" mean?') are unquoted;
  dislikes are FACTS (`Relation::Dislikes`) — small talk kept only likes,
  and the checkpoint is positional postcard, so a new field there would
  break every save file; "how much did X spend" sums stated prices,
  refusing mixed currencies and an unpriced item.
- Left alone on purpose: "Half of them are girls. How many boys?" — only
  answerable by assuming every student is a girl or a boy, an unstated
  premise of exactly the kind the readers refuse.

A sixth session (2026-12-17, ~40 turns, two sittings sharing one memory
file) found these, all FIXED and stub-verified (`tests/turns.rs`, last
eleven cases; `validator_constraints.rs`, last four tests):

- **"Do you remember my name?" denied an introduction.** "I'm Tomás." is
  CONVERSATION state (saved with the conversation, forgotten by "Clear
  this conversation." — `event_dialogue.rs` pins that it never becomes a
  durable fact); "My name is…" is memory. "What is my name?" read both,
  the two "remember" questions only memory. They read both now
  (`Context::about_user`). Filing the introduction into memory was tried
  first and broke three `event_dialogue` tests — that is the design, not
  an oversight.
- **Facts with any verb** (`answer/verb_facts.rs`): "Priya grows
  tomatoes." was forgotten — the fact parser knew only is/are, like and
  has. Filed with the verb AS TYPED (reads back as said); "What does Priya
  grow?" / "Does Priya grow roses?" match on its LEMMA. Subjects are names
  or my/our + noun only ("the dog chased…" is a story); never a negated
  sentence; a do-question's No needs a stated dislike. A person's facts
  sit under their role ("my neighbour", from "My neighbour Priya grows…")
  OR their name, so both are read. The appositive splitter now takes any
  finite verb (lexicon-checked: "my favourite Beatles song is" is no
  naming).
- **A fact is one sentence**: "Tom has 30 dollars. He spends 12." was ONE
  "has" fact whose object crossed the boundary. `learn_from_statement`
  refuses multi-sentence input.
- Reading: a bare-plural subject is a RULE ("Gadgets are useful."), "a
  kind of gadget" is a gadget, and a plural kind enters deduction through
  its own rule ("Can whales fly?" — can't tell from "some mammals"; "Do
  whales breathe air?" — Yes), evidence deduplicated. "and then bought 5
  more" shares the subject before it (the count was dropped). "How much
  do I have left?" is a money count (currency units only — not apples).
- "Are tomatoes vegetables?" failed: no "-oes" singular. Tomato is now
  under fruit AND vegetable (not exclusive; each is a partition parent,
  which only separates their own children).
- Echoes are built from the lowercased turn: capitals the user typed
  mid-sentence are restored ("Lisbon", "Paris"), and a trailing aside is
  dropped ("worn out, honestly" no longer echoes "honestly").
- A case-fix suggestion now AGREES with its "and" subject ("Priya and I
  GO", "He and Ann HAVE"); "or" is left to its nearer conjunct.
- "Bye, Lexi!" was refused as ungrammatical: a vocative "Lexi" is dropped
  first. "What's the weather like?" defined "like"; "what is X like" is X.
  "Who is Lexi?" is itself. "Yes — shoe is a clothing.": a MASS category
  takes no article (`lexicon::is_mass_noun`; clothing, jewelry, footwear,
  music joined `NO_REGULAR_PLURAL`).
- Engine: jazz/rap/funk were verb-only and blues/techno unknown ("Elena
  likes jazz." rejected); `movie` sat in `verbs/sublexicon.rs`; "Sam
  watches films." read "Sam watches" as a plural noun subject — rule
  0-plsubj now takes a NAME (singular) and a name closing "X and Y"
  (plural). The concrete-noun gap filler also takes words known not at all
  (arc) or only as a non-colour ADJECTIVE (metal, plastic, oval, rainbow).
- Left alone: "I'm tired." -> "Do you already have pajamas?" is the goals
  planner (pre-existing, deliberate); "The children was playing" still gets
  no specific diagnosis (see below); "a rainbow pattern" validates with
  `pattern` tagged as a verb.

A seventh session (2026-12-18, ~40 turns, two sittings) found these, all
FIXED and stub-verified (`tests/turns.rs`, last seven cases;
`validator_constraints.rs`, last three tests):

- **"I don't like dogs." REJECTED — on main, for months.** So did "He/Tom/
  The man doesn't like dogs."; "I don't like broccoli." passed. negation.rs
  was authored one shape at a time and the present tense never got a
  plural object, a name or a noun-phrase subject. `patterns/
  negated_statements.rs` composes subject × do/does/did + not (+ adverb) ×
  bare verb × complement, `licensed` (`neg_st_`) only by the literal
  do-form + "not" ("He wants not eat apples." leaks without it). The
  ratchet caught the cross product authoring "it do not…" (PronounSg3 ×
  do) — that cell is skipped, like "X and Y does". The generator writes
  do/does/did + not for the shape on aux seeds.
- **An unknown NAME failed every clause split**: "I'm Kenji and I'm a
  nurse." rejected while the "Sam" twin validated with IDENTICAL tags. A
  re-judged clause is re-resolved lowercase, so "kenji" became Unknown
  there. `NAME_STANDINS` (validator.rs): a word the whole sentence's
  resolution read as a name and the lexicon does not know is judged as
  "mary" inside `clause_is_valid` — set per `validate`, restored on drop
  (`validate` re-enters itself). Lowercase "kenji" is still an unknown.
- A suggestion built from expanded words is RECONTRACTED when the user
  contracted ("She doesn't like coffee", not "does not").
- **A wrong number**: "I had 20 dollars. I bought a sandwich for 7
  dollars." answered 20 — the price went to `costs` (for "how much did X
  spend") and never left the money. `Quantities::pay` takes it off the
  buyer's OWN stated count of that currency; unstated money stays unknown.
- The topic fallback quoted a passage LABEL ("I don't have that
  information about "the comparisons"") for a conditional question with
  its own antecedent. Labels and "If …" questions are excluded.
- Memory: a TAUGHT name is a verb-fact subject though the resolver reads
  it as a noun ("Hiro teaches math"); a verb fact's object keeps typed
  capitals; "where/when does X V" read place/time phrases; "what does X
  do" lists X's verb facts (not residence); asked by NAME, answered by
  name. Ages are facts ("three years old"; "How old is Mochi?"). "Mochi
  doesn't like dogs." is a Dislikes fact, which earns "Does Mochi like
  dogs?" its No. A naming "my cat is named Mochi" adds the edge Mochi IS-A
  cat to the concept graph, and reasoning replies restore the name's
  capital and drop its article (`with_names`). "What do you know about
  Mochi?" reads the name AND its role; "What did I tell you about X?" is
  the same question.
- Turns: "My name is Kenji and I'm a nurse." / "I'm Ada and I'm a
  teacher." keep the occupation; a lead-in ("I forgot to tell you,", "By
  the way,") is peeled — never "actually,", which marks a correction.
- Comparisons take multi-word names ("Mount Fuji"), and one that
  CONTRADICTS what was told is refused with the chain and the way out
  ("say “Forget Mount Fuji.” and tell me again").
- Left alone: time arithmetic ("leaves at 3 pm, takes 2 hours — when does
  it arrive?") is a missing feature; "Can you tell me a fun fact?";
  passage comparisons are not memories, so the next sitting cannot answer
  from them (by design).

An eighth session (2026-12-18, ~40 turns, two sittings) found these, all
FIXED and stub-verified (`tests/turns.rs`, last four cases;
`validator_constraints.rs`, last three tests):

- **"Amara moved to Canada last year." REJECTED**: `last` took its verb
  reading. Rule 0-last makes it the modifier before a time noun ("It will
  last a year." keeps the verb), and `clause_is_valid` peels a trailing
  last/next/this/every + time noun, accept-only.
- **That peel exposed a leak older than it**: "I saw she yesterday." had
  always validated — `check_pronoun_case` read only the FINAL word, so any
  adjunct after the object hid it. It now steps over one adverb or time
  phrase (never not/too/either: "So do I now." stays valid).
- **Every tag question rejected** ("You like tea, don't you?", "They left,
  did they?"). `tag_question_start` peels operator + [not] + pronoun when
  they AGREE ("doesn't you", "aren't it" still reject; "aren't I" is the
  one exception English makes), and the head must validate as a
  statement. A weather remark gets an honest "I can't see outside".
- Memory: "I'm a student from Mexico." keeps both halves; "I'm from…"
  REPLACES an earlier origin (`forget_relation`, one relation of one
  subject — rebuilding the store would have dropped the agenda and
  episodes); "I'm studying…" is filed; the user's facts read "you are
  from", not "you is". A verb-fact subject may be my + ADJECTIVE + noun
  ("My best friend Amara plays…"); "What instrument does X play?" is "what
  does X play"; "Who plays the violin?" reads every verb fact, said by the
  taught name; "where does X live" answers from "X moved to …". The prose
  fallback over the last statement restores the capitals it was typed with.
- Counting: a generic "A spider has eight legs." is a RATE (off the
  ledger — it is no one's holding), so "How many legs do two spiders
  have?" is 16; "how many siblings" sums the owner's counts whose unit IS
  a sibling in the taxonomy (brothers + sister), and only those.
- Left alone: "Is Pepper older than Mochi?" with Mochi never compared is
  refused generically; "I last saw him in May." rejects (`may` tags
  Auxiliary).

A ninth session (2026-12-18, ~40 turns, two sittings) found these, all
FIXED and stub-verified (`tests/turns.rs`, last six cases;
`validator_constraints.rs`, last five tests):

- **Engine.** `sofia` (and `nigel`) were BULK common nouns, so "Sofia loves
  horses." read the compound "sofia loves" with `horses` its verb — the
  census-name residue again; removed from the bulk list. "Sofia is seven."
  rejected: a number predicate had a frame only for a pronoun subject
  (`meas_np_be_num`, composed NP). 0-plsubj gained a GERUND twin ("Maria
  loves drawing horses." read `horses` as the verb). **"The childrens are
  playing outside." VALIDATED**: `children` carries a stray singular
  reading, so the plural generator built "childrens"; `DOUBLE_PLURAL_STEMS`
  guards the generator and the dynamic detector, and Lexi says why
  ("“children” is already plural"). 0-vobj2 (late in the cascade — an
  earlier rule restores the verb): "tomatoes and PEPPERS this summer" is a
  coordinated object, not a verb with "this summer" as its object; gated on
  the first verb NOT being third-singular ("sells eggs and milks every
  morning" is two predicates).
- **Pronouns across turns**: "My granddaughter Sofia is seven. She loves
  drawing horses." files the second about Sofia (`Context::last_person`,
  gender-checked; the echo shows the reading).
- **The user's deeds are facts** ("I grew tomatoes and peppers this
  summer."): a first-person PAST verb with something after it, never a
  mental or speech verb (`NOT_DEEDS`: thought, said, felt…) — so "I like
  cats" and "I thought about it" stay chat. A yes/no question matches one
  conjunct of the stored object. "where did I walk" reads "to".
- **Grammar checks**: "Can you check this sentence: …" and 'Is "…"
  correct?' are judged.
- **A first-person passage was no passage**: prose read no subject in "I
  walked…", so "What did I buy?" had no answer. I/we are fixed referents in
  prose; "where did X V" answers the place phrase; a coordinated object is
  answered whole. Counting what was SEEN ("saw three boats and two
  seagulls") is a sighting, off the ledger — "how many boats do I have"
  stays unanswered. The ledger now carries the last subject through
  sentences with no count ("Tom walked… He saw three boats") and drops a
  leading "Yesterday"/"Then" from the owner.
- Logic: "I am an engineer." is a membership; the reply quotes it back as
  "You are an engineer." Taxonomy: gull, seagull, pelican, heron, stork.
- "What should I do on Sunday?" reads the agenda; "When does Olga bake
  bread?" matches a fact whose object starts with "bread"; "I live in a
  small town near the sea." is a residence (still per conversation, by
  design).
- Open, pre-existing: "Maria love drawing horses." and "The girls loves
  drawing horses." VALIDATE (read as compounds); "Can penguins fly?" has no
  ability knowledge; "Yes — seagull is a bird." lacks its article (the
  reasoning crate cannot tell a noun from an untaught name there).

A tenth session (2026-12-18, ~26 turns) found these, all FIXED
(`tests/turns.rs::tenth_session_fixes`; `validator_constraints.rs::
a_name_before_an_s_homograph_is_its_subject`, stub-verified):

- **Engine: a name before an -s noun/verb homograph read as a plural
  noun.** "John WALKS to school.", "John works hard.", "John plays the
  piano." REJECTED (verbless clause) while the pronoun twins passed;
  "Priya works as a nurse." validated but with no verb, so Lexi filed
  nothing. 0-plsubj only covered name + homograph + homograph. A bare
  sibling rule promotes the -s word to VerbSg when the name run opens the
  clause, is not the end of an "and" coordination, and no later finite verb
  exists ("Ford trucks are reliable" keeps the compound).
- "I goed to the store." got "Tell me more about that.": the reflective
  follow-up ran before the invented-past check (which only ran for
  non-first-person openers). `nonword_correction` now runs first.
- "Ines is a nurse." echoed "Ines are a nurse." — a name in -s read as
  plural; "What does Ines do?" answered "ines is a nurse." and "What does
  Felix do?" answered by role ("Your brother is…"). Asked by name, answered
  by the name as typed.
- "The dog ate the theorem." echoed "Got it. Dog ate the theorem.": an
  event's actor is stored as its head word (the event save format is
  positional, so no field was added); a common-noun actor is now SAID with
  "the", via `Event::said` at sentence starts.
- A renaming ("My name is Rowan." after Joey) now says the new name.
- Small talk: "I just got back from a long hike…" asks "How was the
  hike?"; "My legs are really sore." gets sympathy — `sore` and other bodily
  states joined the sentiment table, and only a word with known sentiment
  draws a reaction ("My car is blue." is still just a fact).
- Open, pre-existing: "John walk to school." VALIDATES; "Ford trucks are
  reliable." rejects (`ford` tags VerbBase).

An eleventh session (2026-12-18, 27 turns) found these, all FIXED
(`tests/turns.rs::eleventh_session_fixes`; `validator_constraints.rs::
a_participle_after_a_linking_verb_is_adjectival`, stub-verified):

- **Engine: "I feel stressed." REJECTED** while "I feel worried." passed —
  0-link only retagged words with an adjective reading, and participles are
  deliberately not given one. A regular -ed participle after a LINKING verb
  (not the copula) with no object after it is now adjectival. Also fixes
  the open "He felt betrayed.", "They stayed married.", "He remained
  seated."; "I feel stressed the dog." still rejects.
- `rufus` was a bulk common noun (census residue, like sofia), so "Rufus
  loves chasing squirrels." read "rufus loves" as a compound. Removed; and
  `verb_facts::parse` now re-tags a sentence opening on a TAUGHT name with a
  stand-in name, for pets called by ordinary words.
- "How many pets do I have?" — a count told in an EARLIER turn: the ledger
  read only the last statement. `reading::count_from_memory` replays the
  owner's remembered "has" facts through the same reader. Two ledger gaps
  under it: "two cats and A DOG" never counted the dog (an article in a
  verbless continuation of a state clause is one), and "pets" is the
  owner's animals (no "pet" concept is claimed of every cat).
- "Yesterday I baked …" was not a deed: a fronted time phrase is moved to
  the end before the deed parser reads it.
- "Yes — dolphin is a mammal.": a one-step answer opened on the bare stored
  subject. Lexi (`with_subject_article`) adds the article when the subject
  is in the shipped taxonomy and not a taught name; the reasoning crate
  cannot tell "sam is tall" from "dolphin is a mammal", so it is not done
  there. `a_mass_category_takes_no_article` was updated to the new subject.

Lexi also now speaks the validator's own diagnosis on a reject ("'him' is an
object pronoun used as the subject — use 'he'. Did you mean …") instead of
"doesn't parse", and names unknown words.

**Agreement rejects now say why** (2026-12-18). "The cats is sleeping."
was rejected with NO issue: the agreement checks run only when a pattern
matched, and a disagreeing sentence usually matches none, so the commonest
learner error was refused in silence. `explain_subject_agreement` runs
AFTER the verdict, only on an Error with no issue — so it cannot create a
reject — and speaks only if its corrected sentence VALIDATES, which is
what keeps it honest about "sheep" or "the team are". It reads the
clause-opening subject (pronoun, NP, "X and Y") and the verb after it;
"The boy RUN fast" tags as the compound "boy run", so in a verbless clause
a compound's last noun with a plain verb reading is read as the verb —
here only. Clause-initial only: "I saw that the cats is asleep." still
gets no reason. Found on the way, open: "The dog bark." VALIDATES, as the
heading fragment `hf_compound_det_sg_sg`.

**Comparisons chain across turns** (2026-12-18). "Jupiter is bigger than
Earth." is filed as a fact (`reading::comparison_fact`, relation "is
bigger than"; the generic " is " parser used to file "bigger than earth"
as a property and then refuse it as too long), and a comparison question
reads EVERY remembered comparison as one passage through the same
`Comparisons` reader (`compare_from_memory`) — one transitive ranking, not
a second closure. "Why?" gives the chain; no chain is "I don't know", and
another axis never chains in. The echo now restores capitals in the
OBJECT as well as the subject ("... than Earth").

## The embedded-wh wave (patterns/embedded_wh_crossed.rs)

+144 patterns, and the wave that closed the lexi_test reject above. Four things
worth keeping:

- **The bug was the DIAGONAL of a product.** `embedded_questions.rs` and
  `embedded_wh_expanded.rs` vary the matrix and embedded verb forms TOGETHER —
  vpl with vpl, vsg with vsg. The two clauses have separate subjects, so their
  forms are independent. The new module crosses matrix subject × matrix verb ×
  embedded clause, adds the subject-GAP case ("Nobody knows what happened",
  which neither older module had at all), and adds the interrogative matrix
  ("Do you know …", Question purpose).
- **Identical tags, opposite verdicts — so the tags cannot be the explanation.**
  `I know what he wants.` and `I know where he lives.` resolve the same and used
  to disagree. `examples/probe_embedded_wh.rs` prints `matched_patterns` for the
  PASSES, not just tags for the failures, and that is what showed the first was
  riding `trailing_adjunct`, a fallback, rather than an analysis. When two
  sentences share tags, print what MATCHED.
- **Do not cross what cannot agree.** The subject table pairs each subject shape
  with the verb forms it licenses, so a det+noun subject never gets VerbPl. A
  full cross product would have authored "The man know what he wants."
- **A wave needs its own negative probe, run TWICE.**
  `examples/probe_embwh_neg.rs` is minimal pairs; running it with the wave
  stubbed out is the only way to tell a new leak from an old one. It found one:
  `Do you know what my name are?`, because agreement checks are gated behind
  `!is_question` and a slot pattern cannot say "these two must agree". Closed by
  `Validator::check_embedded_copula_agreement` — the trigger is ORDER, wh-word
  then subject then copula, which happens in an embedded clause and never in an
  inverted matrix one. Three OTHER leaks predate the wave and remain open (they
  ride `trailing_adjunct`).

The zero ratchet then failed with 6 `embwhq` instances, and the fault was the
GENERATOR, not the patterns: `clause_numbers` keeps the matrix subject's number
across the embedded clause, so it filled "do they eat what he **are**". The
pronoun filler was already right (it agrees with its own next finite verb);
`embedded_wh_subject_plural` now mirrors the validator check — same trigger,
same span — so the generator cannot emit a sentence that check must reject.

FIXED (2026-12-17), and fixed the way this note asked — in RESOLUTION, not
with patterns for both tags: `Nobody knows what happens.` rejected while
`Nobody knows what happened.` passed, because `what` took PronounSubj before a
present-tense embedded verb and QuestionWord before a past one. Rule 0-embwh
gives an embedded wh-subject one tag (QuestionWord) whatever the tense, and
the existing patterns then accept it. The agreement half came with it:
`check_embedded_wh_subject_agreement` rejects "Nobody knows what happen."
(`who` is left alone — "I know who are coming" agrees with its referents).

## The August log wave (patterns/log_august.rs)

902 rejected rows from `logs/2026-03-08_August.md`. The lesson of this one is
the TRIAGE, not the patterns.

**Triage before authoring.** `examples/probe_log_triage.rs` sorts a log's
INVALID rows by what would have to change — UNKNOWN (vocabulary), ISSUE (a
reject check fired and named a reason), FRAGMENT (a heading, which SHOULD
reject), NOMATCH (all words known, no check objected, nothing matched) — then
groups NOMATCH by TAG SEQUENCE so a shape occurring twenty times reads as one
job. For this log: **0 UNKNOWN**, 153 FRAGMENT, 15 ISSUE, 412 NOMATCH.
Vocabulary was not the blocker at all. Cap the sentence length: validating
60-word narrative prose 900 times dominates the runtime and answers a different
question.

**A recurring tag sequence is NOT a diagnosis.** It is equally consistent with a
missing pattern and with a mis-read word, and `probe_log_august.rs` separates
them by pairing every case with a control differing in ONE slot:

    "He has many connections."      ok  |  "He has numerous connections."    no
    "When did he die?"              ok  |  "When did Martin Luther King die?" no
    "He won some of the cases."     ok  |  "He won 14 of the 19 cases."       no
    "They were young."              ok  |  "Both were young."                 no

Its `Case` tuple carries a fourth field naming the word a sentence MIS-TAGS, so
the probe reports "N pattern gaps · N tagging bugs" rather than one undivided
failure count. Final state: **0 pattern gaps, 0 leaks, 21 tagging bugs** — the
residual from this log is entirely RESOLUTION, listed at the end of the probe
(`Still`→Adverb, `poor`→NounSg, `kind`→Adjective, `Louise`→VerbBase,
`behind bars`→Adverb+VerbSg, title-case `Born`→ProperNoun, …). Do not author
patterns over those; a later tagger fix would break them.

+391 patterns for the families whose tags were RIGHT: do-support questions with
any subject and complement (the engine had only the wh + do + PRONOUN case, so
"Did he go to the store?" and "When did Martin Luther King die?" both failed),
adjective-modified bare plural objects, let-us hortatives with a complement,
proper-noun-subject passives with stacked adverbs, and partitive numerals.

Two of the log's rejects were not patterns at all, and both were the same shape
as the embedded-wh finding — two pieces of the engine written apart and
disagreeing:

- **Bare quantifier subjects.** Resolver rule 0-e retags `both`/`many`/`most`/…
  to PronounSubj before a finite verb, but the agreement table only knew
  `we`/`they`/`you`, so all of them were judged third-singular and
  "Both were young." rejected with tags identical to "They were young.".
  `both`/`many`/`several`/`few` are now plural — which also buys precision, as
  "Both was young." now rejects where neither direction was judged before.
  `all`/`most`/`some`/`none`/`any`/`more` are left **unjudged** (`None`), because
  "All is well" and "All were freed" are both English and guessing either way
  manufactures a false reject.
- **`check_number_agreement` reported "cannot read" as "disagrees".**
  `parse_number_value` knows only spelled-out cardinals, so every DIGIT and
  Roman numeral before a noun hard-rejected its sentence with no issue reported.
  An unreadable numeral is now unjudged. Digits are deliberately NOT taught to
  the parser instead: a four-digit numeral before a noun is usually a YEAR, a
  modifier rather than a count, and reading "the 1935 revision" as 1935
  revisions would just trade one false reject for another.

## Lexi's memories are SAVE FILES (crates/lexi/src/memory/store.rs)

Postcard, written to `crates/lexi/memories/` — gitignored runtime state, one
file per memory, so several can sit side by side and be switched between by
passing a path. Postcard is what the rest of the tree already persists with, so
this added no format to read, debug or version. It is NOT an ML dependency:
what has to stay out of a default `lexi` build is BURN, and `cargo tree -p lexi`
still shows zero.

The store used to be a Markdown table, chosen so a memory could be read, diffed
and hand-corrected. Three things kept that from being a loss:

- **The table WRITER survives as `save_markdown`** — an export, not the save
  path — and `load` still READS it. So a memory can be dumped, hand-edited and
  loaded straight back, and an existing `lexi_memory.md` keeps working and is
  rewritten as a save file on the next exit. Same migration discipline the v1
  tab-separated format already got.
- **The sniff is the MAGIC string, not the extension.** A file's name is not
  evidence about its contents; a memory copied to another path must still load.
- **Row-level damage tolerance is replaced by ATOMICITY.** The table could skip
  a malformed row; a binary file has no rows to skip, so the guarantee comes
  from `write_atomic` — serialize fully, write a temp file, rename over the
  target. A reader only ever sees a complete save or the previous one.

**Capped at 20 MiB (`MAX_SAVE_BYTES`), bounded on WRITE.** The file is read in
full at start-up, so its size is start-up latency directly. Over the cap, facts
are EVICTED rather than the save refused — refusing loses the whole session,
which is a far worse answer to "your memory got large" than forgetting the least
useful part. Eviction order is confidence ascending then `learned_at` ascending,
so a directly asserted recent fact outlives an old inference, and the largest
surviving suffix is found by BINARY SEARCH (log2(n) encodes, not one per dropped
fact). `save` returns a `SaveReport`; the REPL prints the drop count, because a
memory that quietly shrank would look like Lexi forgetting at random.

Gotcha, paid for: `tests/memory.rs::scratch` derives its path from the test
NAME and the tests run in parallel, so two tests sharing a key race on one file.
That is what made `a_legacy_possessive_name_fact_is_migrated_on_load` fail only
in the workspace run.

## Lingua and the hybrid (crates/lexi/src/lingua.rs, answer/social.rs)

Lingua is a tiny CPU network (73-token vocabulary, 12-token window, 4-bit
weights, `experiments/lingua/dialogue4.npz`) trained on 16 SOCIAL reply types,
four phrasings each ("I feel tired" -> "Would you like to take a break?"). Code
copies the one name and one activity (`activities.txt`) into its slots.
The 73 tokens (the npz's `vocab` array) are 63 words, the two slots
`person` and `hobby`, four control tokens (`<pad> <unk> <reply> <end>`)
and four punctuation marks (`! , . ?`). `:lingua` lists 69 — every
token except the punctuation.

**The hybrid is RULES FIRST, LINGUA WHERE THEY ARE SILENT.**
`social::phrase` runs after the whole rule pipeline in `reply_with_mind`; it
fires only when the rules' reply is a last resort (`answer::is_last_resort`:
the grammar-only acknowledgements) or the neutral "Tell me more about that."
On Lingua's own 64 prompts that took silent turns from 15 to 1. Three rules:

- **Lingua plans, the engine writes (2026-12-19).** Lingua's output is no
  longer spoken. `answer/speech.rs::plan_of` matches it against Lingua's 21
  trained replies and returns a `Plan` (which reply, with the user's name and
  activity); the engine's `speak` module writes the plan from clause
  descriptions and judges each sentence (`speak::say`), so a reply the
  engine would reject is never said. `speech_tests` pins that every trained
  reply is rewritten word for word and validates. Anything Lingua emits that
  is not a trained reply is no plan, and the rules' fallback stands. The
  helpers that took one word from Lingua (`interest`, `alternative`,
  `outing_question`) pass that word into a plan too. The "Lingua words"
  rule below describes the earlier design.
- **Lexi decides, Lingua words.** `Model::reply` refuses unknown words and
  rejects a reply that drops or swaps a name or activity, or flips a dislike.
  So the model can change how a turn is answered, never what it is about.
- **A model's sentence is ATTRIBUTED.** "why?" says Lingua phrased it and what
  the rules' fallback was. Never pass model output off as a rule's.
- **The grammar engine is the SECOND check.** `social::grammatical` requires
  every sentence of Lingua's reply to validate, or the rules' fallback
  stands; pinned both ways by `social::tests`. It could not be the gate at
  first: the engine rejected 11 of Lingua's 16 replies, all ordinary English,
  controls failing too ("Did you and John enjoy the game?"). Now 16/16 — see
  "The small-talk wave" below. Battery:
  `crates/lexicon-grammaticae/examples/probe_lingua_replies.rs`.

`:lingua <prompt>` talks to Lingua with nothing between: its raw reply
plus the engine's verdict (the gate the hybrid applies), or the words it
cannot read when it declines; bare `:lingua` lists its vocabulary. It is
not remembered and changes no state. (`:lingua X` used to be a prefix
stripped off an ordinary turn; `:raw-lingua X`, the bare reply, is what
`experiments/lingua/check_native.py` drives and is unchanged.) When
Lingua declines, `:lingua` shows the engine's READING of the prompt and
each step (see the next section). Lingua is NOT to be retrained.
The verdict is judged sentence by sentence, as the hybrid does — judged
whole, "Nice to meet you, Ada. How are you?" looked rejected and was
wrongly recorded here as a greeting that always falls back.

Elsewhere Lingua only picks between strings Rust already wrote (the interest
verb and the dislike question are constants of a fixed prompt), which is why
it needed a real job. Pinned: `tests/lingua_hybrid.rs`, stub-verified, with a
`not(feature = "lingua")` arm where the hybrid is a no-op.

### The engine as Lingua's READER (answer/lingua_read.rs)

Lingua is NEVER retrained. What can move is how many prompts it can be
GIVEN: when it declines a prompt as typed, the engine rewrites the prompt
into Lingua's 63 words, and every change is recorded — `:lingua` prints it
and "why?" says "It cannot read “…” as typed, so I gave it “…” — …".
Battery `examples/probe_lingua_read.rs` (lexi): 16/16 training prompts read
RAW (the reader is never consulted for them), paraphrases 0/21 -> 17/21,
must-stay-unread 0 leaks. Pinned in `tests/lingua_read.rs`, stub-verified.

- **Raw first.** `social::generate_read` tries the typed prompt, then the
  reading — so a prompt Lingua already handles cannot change.
- **Synonyms by base form, re-inflected**: "attempted" -> attempt -> try ->
  "tried" (the vocabulary word whose lemma and form match). Same part of
  speech; forward edges (the word's own list) before back edges (a
  vocabulary word listing it); at most TWO hops, recorded ("hate" -> dislike
  by way of detest); never into an antonym of the source.
- **Trimming** drops an unknown adverb/interjection, an adjective before
  an activity, and a trailing prepositional phrase of noun-phrase words
  ("on weekends") — never a name or activity inside it.
- **Slots**: an activity Lingua's list lacks is one when the concept graph
  files it under sport/game/hobby/… (`answer::activity_kind`, taught facts
  included) or it is an -ing verb right after like/love/went/tried. Lingua
  takes them through `Model::reply_with`, which widens ONLY the slot; its
  name, activity and polarity guards are unchanged.
- **A negation is never dropped or produced**, and anything else unknown
  is an error naming the word: Lingua then declines as before. "I'm not
  tired" has no reading, by design — Lingua cannot say anything true to it.
- The four misses are IDIOMS ("worn out", "into knitting", "favorite
  pastime", "you can call me"): restructuring, which no synonym, drop or
  slot can do. A phrase table would be the next step; it was not added.
- Thesaurus data it needed: hey/howdy/hiya as synonyms of hello.

Engine bugs found through Lingua's replies, fixed with tag tests: "How did
surfing go?" (a gerund subject after a do-operator, rule 0-gersubj),
"Does music help?" and "Did he stop running?" (no frames: `soc_do_v_bare_`,
`soc_do_v_ing`), "stop eating LUNCH" (0-vobj now fires after an -ing verb;
its bare-verb exemption is only verbs that take one DIRECTLY — "watch him
dance" needs the object, so "watching dance" is a noun object).

### The small-talk wave (patterns/social_questions.rs)

Triage first (`examples/probe_lingua_triage.rs`: each reject + one-slot
controls), and it split cleanly. FOUR were tagging, fixed in the resolver
with tag tests (`small_talk_tagging`):

- **0-gerund**: an -ing word after a GERUND-TAKING verb (a closed list, by
  lemma) or after `about` is a noun when nothing it could govern follows —
  "Ada likes rowing", "about rowing". "She likes rowing." passed only through
  a pronoun-subject gerund pattern. "avoids eating the cake" and "is rowing"
  keep VerbIng. The first cut fired after ANY verb, and the zero ratchet
  caught what that cost: `been` tags VerbPast, so "He had been eating."
  rejected. The verb must also not sit in a verb chain. The ASPECTUAL verbs
  (keep, start, begin, stop, quit, finish) are deliberately NOT on the list:
  their -ing is the clause's own verb phrase, and with them "He keeps
  running to the store." read `running` as a noun. A side effect remains for
  the verbs that are on it: the pronoun-subject `ger_*` patterns no longer
  see a sentence-final gerund (it is NounSg now), so "She likes rowing."
  validates through the transitive frames instead. No verdict moved.
- **`about` before `it`/`you`/a gerund** stayed an Adverb: the opens-an-NP
  test knew object pronouns, but `it` and `you` register as SUBJECT ones.
  The gerund counts after `about` ONLY — the first cut let any of the
  homographs take one, and "She walked around singing." read `around` as a
  preposition (`only_about_takes_a_gerund_as_its_object`).
- **0-strand**: a sentence-final about/around/through/across in a
  wh-question is a stranded preposition ("What are you excited about?").
- **`fun` was not in the lexicon at all** ("Rowing is fun." Unknown).
- `did`/`do`/`has`… are function words for the name rules, CHECKED FIRST:
  "Did Ada and Bo" made `did` a first name, because `name_content` let a
  content tag bypass the list.

The rest had correct tags and no frame. `social_questions.rs` composes a
plain or COORDINATED subject with do-, modal-, rather-, causative-made and
stranded-progressive question frames; and the validator strips a TRAILING
vocative (one or two proper nouns, or "my" + noun, after the last comma),
accept-only, re-validating the head with its terminal mark restored.

**A slot names a TAG, so an operator slot is any finite verb.** The first cut
validated "What wanted they like about music?" and "What liked you eat?" —
the do-frame's operator was `VerbPast`, the causative's any past verb.
Slots cannot name a word, so `social_questions::licensed` checks the literal
operator (do/does/did, make/let, a modal, "to") and the three matchers that
can return these frames (`match_question_pattern`, `match_pattern`,
`match_non_error_pattern`) drop a match it refuses — the same lexical check
the modal frames already had. Coordinated subject × "does" is not authored
at all: it is the error, not a frame. Two consequences:

- **The generator had to learn it too.** Its do-support fill fired only
  before a PRONOUN, so "did the boy and the dog eat" was never built and the
  coordinated frames became unsatisfiable. `instantiate` now also writes a
  do-form in operator position (sentence-initial, or after the wh-word and
  its adverb) before any noun-phrase subject + bare verb — aux seeds only.
- **The older question patterns have the same hole**, and a per-pattern
  filter cannot reach them all: "Where went he go?" validated through
  `q_wh_verbpast_sg3_verbpl` and two others. `check_lexical_operator` judges
  it on the WORDS instead, and only where the reading is forced — a fronted
  non-operator verb, then he/she, then a BARE verb. An embedded clause after
  he/she would carry -s ("Who said he LEFT?"), so the bare form can only be
  a main verb under an operator. With I/we/they/you the string is also an
  embedded clause ("Who said they like it?"), so "Where went they go?" is
  deliberately left alone. `come` is exempt ("How come he left?"); the
  causatives need no exemption because they take an OBJECT pronoun.
- **Do not license more than the error requires.** Requiring the word
  "rather" in the rather-frames cost the ratchet two patterns (the generator
  fills adverbs with quickly/soon/…), and modal + subject + ANY adverb +
  base verb is English ("Will you quickly check?"). Only the modal is checked.

The negative probe (`examples/probe_lingua_neg.rs`, run against HEAD too)
found three leaks the wave opened, two closed:

- **"Ada like music." already validated** — the vocative guard in the
  agreement walk treated ANY opening ProperNoun + plural verb as an address
  ("John, come here" with the comma dropped). Now it needs the comma mask
  to show a comma. The gerund fix only exposed it as "Ada like rowing.".
  Trade: "John come here." rejects, as "Wait my friend!" already did — and
  the ratchet's `render` now writes the comma for a leading name + one of
  the generator's plural/base verb fillers (a copy of its pool, so keep the
  two in step), so `voc_proper_imper_adv` instantiates as "Martin, eat
  quickly.".
  The first cut closed only the bare sentence: "Ada like music, Bo.",
  "…, my friend." and "Yesterday, Ada like music." still validated, through
  `comma_structure`. Two causes, both worth knowing:
  - **A re-matched SPAN has no mask of its own length**, and "no mask" read
    as permissive. The guard now has three cases: a mask for this length
    (read it); a mask for ANOTHER length (`comma_mask_present` — a comma
    segment or peeled clause, and a segment cut AT commas cannot hold
    name + comma + verb, so no address); no mask at all (unchanged).
    Trade: the matcher collapses a two-token name run, which changes the
    length, so an addressed "Mary Ann, come here." takes the span reading
    and leans on the leading-vocative peel.
  - **`CapsHintGuard` CLEARED on drop**, and `validate` re-enters itself
    (both vocative peels call `is_valid`), so the outer sentence lost its
    masks for everything after the first peel. It now RESTORES the previous
    masks — at top level that is still "nothing". Any new code that keeps a
    guard must drop guards in reverse order of creation, which `let` scoping
    gives for free.
- `check_inverted_copula_agreement` steps over a wh-ADVERB ("How often does
  you…") and reads "he AND Ada" as plural — the coordinated frames made
  "Do he and Ada like it?" a false reject otherwise.
- **Do-questions with an adjunct, an object homograph, or a past main verb**
  (2026-12-17). "Did he give it to her?" rejected — no question frame carries
  a trailing adjunct, and `trailing_adjunct` is statement-only because
  `clause_is_valid` knows only statement patterns. `question_trailing_adjunct`
  peels up to three (PP, adverb, particle) and re-matches QUESTION patterns,
  accept-only; the whole-sentence checks still run. Rule 2b now retags the
  word after a do-question's bare main verb as its object ("Does he need
  HELP?") or adjective ("take LONG"), except after go/come/help/let/… which
  do take a bare verb. `check_do_operator_past` rejects "Did he walked?",
  which rode the "Had he walked?" inversion patterns.
  **The fallback exposed two holes the negative ratchet then caught** — a
  stripped head is judged by patterns alone, and "Whom shall dance?" and
  "What wanted they like?" had only ever been rejected because nothing
  matched. Closed at the root: `check_whom_subject`, and
  `check_lexical_operator` now also fires over I/we/they/you unless the
  fronted verb takes a clause (`CLAUSE_TAKERS`) or object + bare verb. The
  lesson: a new accept-only fallback is a probe of every "rejected because
  nothing matched" — run the negative ratchet before trusting it.
- **A third round of everyday rejects** (2026-12-17), each a tag problem or a
  one-frame gap: an embedded clause's verb read by its adjective reading ("I
  know what you MEAN." — rule 2b's promotion needed a do-operator, so a new
  sibling handles wh-word + subject pronoun + verb-capable word at clause
  end); go/come/help + bare verb in questions ("Did he go eat?", frames
  `soc_*_vv_*`, licensed only when go/come/help is FOLLOWED by a word — "Will
  he see go?" leaked on mere presence), and rule 2b now looks for the object
  after the SECOND bare verb ("…go eat LUNCH?"); the question adjunct peel
  runs from three words and also strips first/last ("What happens next?",
  "Who came first?"). The generator fills the first of two adjacent bare-verb
  slots with "go" on aux seeds, mirroring the frames. Left alone on purpose:
  `will` before `you` tags VerbBase ("will" = bequeath), and ordinary "Will
  you…?" validates THROUGH patterns authored against that tag, so retagging
  it would trade "Will you come see it?" for many — measure before touching.
- Open, pre-existing, found on the way: "Who knows/thinks/said she likes
  it?" (and "Who thinks they can go?") rejects (with or without "that") while "Who knows he left?" passes.
  Tags are right — no frame has a wh-SUBJECT + verb + a full clause with an
  object. A pattern job; it needs its own negative probe for agreement
  inside the clause.
- Open: "What do you like about, Ada?" validates — `about` + name reads as
  a PP across the comma, and `resolve_with_context` sees no token index to
  ask `comma_after`. A punctuation error only.

## The benchmarks as a CORPUS (2026-12-17)

The invariance probes came back clean — `examples/probe_invariance_wide.rs`
(families A–G over stdin, incl. title case and contractions) found 0
violations in ~43k pairs over the test literals and the benchmark prose. The
bugs were found the plain way instead: **validate the grade-5 and bAbI
benchmarks' own sentences** (3,668 distinct, all ordinary English). 145
rejected; now 36, none newly rejected. Battery: `benchmark_prose_*` in
`validator_constraints.rs`. What it took:

- **`afterwards` was the PLURAL of a bulk noun** (`afterward`), 93 of the 145.
  The generated plural beat the adverb. `nouns::rules::ADVERB_NOT_PLURAL`
  stops it (`sideways` too); `bulk_vocab::classify` now files `afterward` as
  an adverb. Other -wards adverbs were never affected — their stems are not
  bulk nouns. Worth a sweep: any bulk noun whose generated plural is a real
  word of another part of speech.
- **Verb-only stems**: feather, hump, nest, object, slice, prey had no noun
  reading, so every plural object read as an -s verb. Measured before adding
  rules: two candidate resolver rules for the same symptom changed NO tag
  once the nouns existed, and were removed — the symptom was vocabulary.
- **0-whn**: the noun of a wh-PHRASE ("which BOOK is…", "how many OBJECTS
  is…") is a noun, unconditionally, as a determiner's is. Not after `what`
  before -s verb + is/was/has/does — that is a free relative ("What MATTERS
  is love"). `much` before a do-operator is the degree adverb; rule 2b now
  steps over a wh-phrase, so the invariant past after it is base. 0-bepast:
  a clause-final past-capable noun after be is the participle ("are LEFT").
- `patterns/social_questions.rs` gained the wh-phrase frames (be + -ing, do +
  bare verb, be + adj/adv/past/superlative) and the stranded preposition
  after an object ("Who did Bill give the apple TO?"). `licensed` checks the
  words (which/what/whose + noun, how + many/much; a superlative after "the";
  no nominative before the stranded preposition), and the generator writes
  which/how many/much and a superlative to match — the ratchet caught the
  superlative frames unsatisfiable until it did.
- Two agreement checks read the fronted noun as the subject ("How many
  objects IS Daniel carrying?"): `check_embedded_copula_agreement` (the
  ORDER trigger — wh, noun, be — is also a matrix wh-phrase question) and
  `check_inverted_copula_agreement`, which now steps over the phrase.

Open, pre-existing: "I know which books are good.", "Do you know what the
boys are doing?", "Like it or not." reject; the engine ACCEPTS a doubled noun
("a cartilaginous fish fish with sharp teeth" — found by Lexi, below); "A
book is a written or printed work of pages bound together." rejects.

**The residue is now ZERO** (2026-12-17): all 3,668 benchmark sentences
validate. Pinned by `benchmark_residue_*`, every mechanism stub-verified.
- Tagging: a quantifier before "of" is a Determiner ("none/all OF the");
  `more` before a noun is its modifier (Adjective — two `compell_more_*`
  patterns in gap_closers2.rs were authored against the old Adverb tag and
  were moved with it); "at first/last"; "what does X mean" (a MENTIONED
  word is the subject); a clause-final time word after be + adjective;
  "did the sky TURN BROWN" (compound subject split back into verb + adj);
  and rule 2b never takes a word right after a determiner for the main
  verb ("Did the dog of the GIRL run?") — except the clause's last word,
  because a bare demonstrative tags Determiner ("what does all of THIS
  MEAN"; `august_log_resolution_fixes` caught that).
- `rest`/`remainder` agree with what they stand for ("The rest are/is"),
  via `is_invariant_noun` but NOT `takes_no_regular_plural` — "rests" is
  still a word.
- Frames in social_questions.rs: modal + NP subject, be + going + to,
  compound object, PP-modified do-subject, coordinated predicate adjective,
  quantifier subject, stranded "about" after be + NP, and wh-SUBJECT
  questions. Each has a `licensed` word check, and each check has a
  negative that leaks without it — "Ought the boy eat it?" for the modal
  one, since `ought` is the one non-modal Auxiliary and needs "to".
- `question_trailing_subordination`: the question twin of
  `trailing_subordination` ("What did Ana do after she added the eggs?").
- The leaks found on the way, FIXED (2026-12-17):
  - **Present-perfect questions had no frame with a noun-phrase subject
    — or any at all for "Has he gone?"** — while the BARE twin "Has he
    go?" validated through the do-frames, whose operator slot is any
    finite verb. `soc_perf_*` frames (licensed by has/have/had in
    operator position), rule 2b-perf (an irregular participle after the
    operator + subject is the participle: "Have the boys LEFT?", "Has the
    boy RUN?"; `you` there is the subject, "Have you finished?"), and
    `check_perfect_operator_bare` rejects a bare verb that is no
    participle at all (come/run/put are exempt — base and participle
    coincide). has/have now agree like does/do in
    `check_inverted_copula_agreement` ("Has they gone?").
  - A clause-final subject pronoun after after/before/until has no verb
    for it, so it is an object: "He left after she." and (question twin
    `check_final_subordinator_pronoun`) "What did Ana do after she?".
    than/as stay exempt ("taller than she").
  - The question adjunct peel took "of the apples RED" as a PP; a PP
    never ends on a modifier. "Is the box of chocolates bigger than the
    box?" had validated ONLY through that misreading, so it got a real
    frame (`soc_be_pps_adj`), and the generator learned the partitive "of".
  - `licensed` now runs in `match_by_purpose` too, so it judges EVERY
    purpose: `inv_cond_had_*` (Fragment) names "had" by tag, and "Wanted
    he gone?" rode it. It now needs the literal "had".
  - "Had I known, I would have come." FIXED: EVERY "have come" rejected
    ("She has come.", "They will have come.") while the "gone" twins
    passed — a participle whose form is also the base (come, become,
    run) read as a present verb. Rule 2b-perf2 retags it after
    has/have/had/having (across not or one adverb; never after "had
    better/rather", which takes a bare verb). Probing that showed the
    declarative perfect itself was patchy — "She had seen it.", "They had
    gone home.", "They have not gone home." rejected, and much that passed
    rode `trailing_adjunct` — so `patterns/perfect_statements.rs` composes
    NP subject × has/have/had (and modal + have) × opt adverb × participle
    × complement, licensed (`perf_st_`) only by a literal has/have/had
    before a participle ("The dog likes eaten the bone." leaks without it).
  - The retag broke `predicate_complements_do_not_over_accept`: "Some of
    you has come here." had rejected only because `come` was mis-tagged —
    the "gone" twin validated. `check_partitive_agreement` now also judges
    some/many/most/several/few/both/all + of + a PLURAL noun phrase (a
    singular one takes a singular verb: "All of the cake is gone";
    none/any are left alone).
  - has/have agreement leaks, FIXED: `check_np_have_agreement` judges a
    noun-phrase subject that OPENS the clause and sits directly before
    has/have ("The boys has left.", "The boy have left.", "John and Mary
    has left.") — never the nearest noun of a PP or relative ("The leader
    of the rebels has fled"). Unjudged: collectives with have ("the staff
    have"), invariant nouns, -s names (James, the Smiths), numerals,
    possessives, or/nor, and a NounSg head in -s with have — `scissors`
    tags NounSg, and "The scissors have gone." was a false reject until
    that exemption (its "are sharp" twin already rejects; a tag fix).
    `check_declarative_perfect_bare` rejects "She has eat it." — only a
    word with no noun/adjective reading ("They have work/fun" is
    possession), never after had better/best/rather.
    The zero ratchet then caught 9 patterns AUTHORED AS the error:
    `logfront_*_have_vpast_*` paired a singular subject with VerbPl
    "have" (now skipped, like the module's `vpl_adj_nounpl`), and
    `abs_phrase_perfect` spelled "having" as VerbPl, so it matched only
    "the boy have made the boy walked" — now VerbIng, and the generator
    writes "having" before a participle.
  - Participle leaks, FIXED: a participle-ONLY form (gone, seen,
    eaten — `is_participle_only`) can never be finite, so it is judged
    on the WORD, not the tag (`gone` tags Adjective in "He walked gone
    home."). `check_participle_without_auxiliary` covers the two
    positions `check_bare_participle_past` (pronoun right before) left
    open: after a LEXICAL verb ("I would want gone.", "She wants not
    seen it." — riding perfect patterns that name have by TAG), and as
    the only verb after a noun/verb homograph read as a compound ("The
    boy WANTS eaten the cake."). Licensed by have/be/get, linking and
    depictive verbs, causative make; an attributive participle before
    a noun is a modifier ("saw stolen goods") — never gone/been. The
    compound arm needs a noun before the homograph ("Job done."), no
    comma ("The bank guards taken, the crowd left.") and no other
    finite verb. `check_serial_finite_verbs` now also steps over
    not/never ("She saw never left." — `left` is not participle-only),
    except after a linking verb or a comma.
  - Open, pre-existing: "They have walk." (walk is also a noun — a
    count noun with no determiner). Found on the way, all rejecting on
    HEAD too: "He felt betrayed.", "He remained seated.", "They stayed
    married.", "He came prepared.", "She lay hidden." (linking verb +
    participle); "He bought used cars.", "They ate cooked food.", "She
    found hidden treasure." (attributive participle); "I want it
    done.", "She has been gone.", "Never have I seen it.".
  - Left alone on purpose: "Are these of the apples?" (grammatical — "are
    these [photos] of the apples", like "Is this of any use?") and "Is it
    going to rains?" — "going to RAINS" and "going to SCHOOLS" are the same
    words-and-tags shape, and nothing short of knowing that rain is
    weather separates them.

## Explaining a concept (lexi answer/dictionary.rs `explain`)

"What is a wolf?" used to print every sense — the VERB first — and four
relation lists. Now: "A wolf is a wild carnivorous mammal of the dog family
that hunts in packs. It is a kind of canine. Like all mammals, it is
warm-blooded and live-bearing." The full entry is the "why?" evidence;
"define X" still asks which sense; science and Enkyklios answers keep their
routes. Pinned: `turns.rs::a_concept_is_explained_not_dumped`.

- **Lexi composes, Lexicon Grammaticae judges, Lingua words — in that
  order.** Every candidate sentence is validated by the engine; a refused
  one is never said, and "why?" names exactly the refused ones. Lingua
  (`Model::fact_join`) chooses only between phrasings the engine ACCEPTED,
  and is credited only when it did choose. If no description sentence
  passes, the caller falls back to the full entry. `explain_checked` takes
  the verdict as a closure so `consult_tests` can veto sentences; it fails
  with either consultation stubbed.
- **Lingua cannot write the content.** Its vocabulary is 63 social words;
  "wolf", "canine" and "hunts" are not in it. Its job here is the join word
  ("and" vs "."), ranked at a branch point like `interest_verb`. Real
  rephrasing would need retraining with a larger vocabulary.
- **The engine was wrong too, and consulting it is how that showed**:
  sentence-initial and post-copular `like` had no preposition reading (rule
  0-like), `prey` had no noun reading. A consultation is a probe of the
  engine — treat its refusals of ordinary English as bug reports.
- Gloss merging joins two glosses only when both endings are whole
  post-modifiers ("of the dog family" / "that hunts in packs"); otherwise
  they overlap and doubled words ("eyes eyes") — which the engine ACCEPTED,
  so `doubles_a_word` refuses them regardless of its verdict.

## The TUI (crates/lexi/src/ui)

`lexi` opens a full-screen TUI on a terminal and the line REPL otherwise
(`--plain`, or a pipe — `tests/hybrid.rs` reads the plain format). Both render
the same `ui::session::Session` output, so they can disagree on looks, never on
content. Three things to know:

- **The palette is chosen for the BACKGROUND.** Colours are hard-coded RGB, so
  a grey that is quiet on black vanishes on white. `LEXI_THEME=light|dark`
  decides, else `COLORFGBG`, else dark. Change a colour in BOTH palettes.
- **Look at it, don't guess.** `LEXI_TUI_SHOTS=<dir> cargo test --release -p
  lexi --bin lexi shots` drives a real session and dumps every cell;
  `python3 crates/lexi/tools/render_shots.py <dir>` draws them as PNGs in both
  palettes. Every layout fix in the polish pass was found that way.
- **The TUI mutes fds 1 and 2** while it is up, so `LEXI_*_TRACE` output is
  invisible there. Trace with `--plain`.
- **The command list TICKERS a cut-off description** (`ticker` in tui.rs):
  hold at the start, scroll a column per `TICKER_STEP`, hold at the end,
  start over; a key press restarts it. Its first frame is exactly
  `ellipsize`, so static shots and rendering tests do not move. The loop
  still blocks in `read` unless a drawn row overflowed
  (`palette_overflow`) — the display stays still when nothing is cut.
- **Scrolled up, the newest message is PINNED** in a "latest" box at the
  top of the transcript (`latest_pin`: Lexi's last reply, or the user's
  turn while it is answered; three lines at most). It takes rows rather
  than covering any, so the scroll offset is clamped against the height
  LEFT after the box — clamped against the full height, "scrolled to the
  top" stopped three rows short of the welcome
  (`a_long_conversation_scrolls_and_clamps` caught it).

## The tokenizer (crates/lexi/src/tokenizer)

A HuggingFace tokenizer's DATA in RON, so the agent tokenizes without the
`tokenizers` crate — `cargo tree -p lexi` must keep showing ZERO ML deps.
`lexi_test` converts (`--example to_ron`), lexi reads.

`distill::distill` cuts a general tokenizer to English and expands it back.
Measured against TinyLlama's 32k over the corpus + the 123k-form lexicon:

    dropped 52.9%   + 3,006 whole words   20,000 final   -9.0% tokens/sentence

Four things are load-bearing:

- **Evidence, not codepoint ranges.** A token survives by FIRING, and by firing
  `min_occurrences` times — presence-only is filtering, not distilling, and it
  starves the expansion of budget (1,476 words -> 3,006 when the threshold went
  from 1 to 3).
- **The floor guarantees encodability.** Every single character survives, and
  under the `▁` convention the MARKED form is synthesized too even when the
  source lacked it. Without that a dropped word cannot be spelled out and
  becomes UNK. `anything_can_still_be_spelled_out_after_an_aggressive_cut`
  pins it at `min_occurrences: 999`.
- **`Encoding` makes `is_exact()` honest.** A borrowed vocabulary
  APPROXIMATES its source model's BPE; a distilled one IS greedy longest-match
  by definition. Same method, different truthful answer.
- **Renumbering is dense and deterministic** (sorted, specials first). Only
  safe because the output is for a model trained AGAINST it, never for the
  source model.

**The bug that made expansion look useless:** `encode` applied the `▁`
word-start marker to every word EXCEPT the first, so a leading word could never
match a `▁`-prefixed entry — "nations" fell back to `nat`+`ions` with `▁nations`
sitting in the vocabulary. Fixing it took `enslaved` from 3 tokens to 1.

## The query language

`src/query/` — one syntax over the engine's three surfaces, exposed as
`lexicon_grammaticae::query()` and the `lg` shell's `:query`:

```text
words     where kind_of mammal and property warm-blooded
words     where similar_to dog > 0.7 limit 10
patterns  where purpose Question and slot VerbBe and len < 5
sentences where valid and contains because
```

Three things are load-bearing:

- **The DOMAIN is named first** because the three surfaces have different
  domains — a word, a pattern and a sentence are not the same kind of thing.
  A predicate from the wrong domain is REFUSED, not silently matched against
  nothing: an empty result the caller cannot distinguish from a typo is the
  worst failure mode a query language has. `tests/query.rs` pins that.
- **`sentences` is evaluated over a caller-supplied slice.** The engine gains
  no I/O. In the `lg` shell that slice is whatever `:read` last loaded, so the
  workflow is `:read <path>` then `:query sentences where not valid` — which
  turns the shell into a corpus-triage tool. `:read` REPLACES the store rather
  than appending, so a query can never answer about a mixture of corpora; with
  nothing loaded the shell says so instead of returning empty.
- **Narrow before filtering.** `kind_of mammal` walks the taxonomy's hyponyms
  and `tag NounSg` uses the lexicon's by-type index; with neither, the
  candidate set is the taxonomy's concepts, not all 160k lexicon words.

It queries what the ENGINE owns. Lexi's learned facts are deliberately absent —
reaching them would reverse the crate dependency.

## Lexicon gotchas

- **Age nouns used to eat the verb (FIXED).** `The child hit the ball.` was
  REJECTED: `child`/`infant`/`baby`/`toddler`/`teen`/`adult` are registered as
  ADJECTIVES in `lexicon/adjectives/age.rs` (for attributive *child care*), so
  `Det + [adj-capable] + [noun∩verb homograph]` resolved Adjective + Noun and
  the clause had no predicate. Rule 0-np already fixed the HEAD and its comment
  promised "Rule 1 restores it once the head is fixed" — nothing did. It now
  promotes the FOLLOWER as well.
  Two guards, both bought with a corpus regression:
  the clause must have no finite verb, and an OBJECT must follow the promoted
  verb (Determiner/Noun/Pronoun/Adjective/Number). "Something follows" was not
  enough — it turned the title "A Free Man in New York" into a clause, because a
  PP follows `man`; and with no follower at all it turned the NP "the safe
  place" into one. `examples/probe_past_homograph.rs` is the battery: 28
  candidates, 1 residual (`spoke`, whose frame "spoke the ball" is correctly
  rejected as an intransitive with an object — a bad probe frame, not a bug).
- **The resolver can see COMMAS now, via `comma_mask`.** `split_words` strips
  them, so "Girl, you are my angel." reached the resolver as
  [girl, you, are, my, angel] — indistinguishable from an imperative, and
  `girl` (which sits in verbs/sublexicon.rs) tagged VerbBase, which then forced
  `you` into object case. `comma_mask` carries the boundary through exactly as
  `caps_mask` carries capitalization, installed by the SAME guard
  (`CapsHintGuard::install_for(sentence)`) so a caller cannot take one hint and
  forget the other — the drift that made the diagnostic examples lie. The VOC
  rule runs LAST in the cascade: placed early it fired for `girl` but not
  `doctor`, because the rules that settle a leading word on its verb reading had
  not run yet. Two guards keep imperatives safe — the tail must contain a
  subject AND a finite verb, so "Stop, thief!" and "Look, a bird!" are untouched.
  On the validator side a leading vocative is STRIPPED and the remainder judged;
  that path had to force a reject as well as accept, because the pre-existing
  trailing-adjunct fallback was waving "Girl, you is my angel." through once
  `girl` became a noun. The forced reject is gated to one comma + a <=2-word
  address + a tail opening on a subject pronoun, so apposition-heavy corpus
  prose ("Emmett Till, a boy from Chicago, was murdered.") cannot trip it.
  A TRAILING vocative is handled too: `check_intransitive_object` read the
  address as a direct object of "wait"/"listen", because the stripped comma made
  "Wait, my friend!" and "Wait my friend!" the same token run. The second SHOULD
  reject and still does — `lexicon::comma_after` is the only thing separating
  them. The exemption is tight: the run must start immediately after the comma
  and reach the end of the sentence, so "He ate, quickly, the bread." does not
  qualify.
- **Agreement checks are gated behind `!is_question`**, so a wh-fronted COPULAR
  question escaped them entirely: `What are I?`, `Who are I?`, `What is I?` all
  validated. The pattern that matched them (`q_what_am_i`) is a bare
  `[QuestionWord, VerbBe, PronounSubj]` slot sequence, and slot patterns cannot
  express "these two must agree". `check_wh_copula_agreement` covers just that
  shape and DOES run on questions; the old gate is untouched, since in ordinary
  inversion the subject follows the verb and the backwards scan would misfire.
- **A do-operator's subject can sit on EITHER side of the negator.**
  `check_do_support_main_verb` skipped it only before ("Did he not eat?"), so
  the commoner contracted form — "Don't you want to see?", which expands to
  [do, not, you, want] — was reported as an operator with no main verb, naming
  the SUBJECT as the culprit ("'you' is not one"). That message is the tell.
- **`does` is also a plural noun (the deer, *doe*).** Two rules took that
  reading and broke some of the commonest questions in English: rule 0-pre
  nominalized a sentence-initial VerbSg with a plural-noun reading
  (`Does it take long?`), and the wh-fronted case fell over whenever the MAIN
  verb did not itself tag as a finite verb — which is exactly why
  `Where does it work?` (work -> VerbPl) resolved while `What does it take?`
  (take -> VerbBase) did not. Rule 2a-do now states it positively: nothing can
  follow do/does/did and be its subject unless the do-word is the operator.
  Found in a real reject log; `examples/probe_logs.rs` keeps that log as a
  battery, with the sentences that SHOULD reject (gerund fragments) listed so a
  future fix cannot quietly start waving them through.
- **Invented past tenses (`runned`, `goed`, `hitted`) used to validate.** The
  dynamic `-ed` detector manufactures a past for any base it can find, and
  nothing said which bases do not take one — the exact mirror of
  `nouns::is_invalid_s_plural`, which had guarded the noun side for ages.
  `verbs::is_invalid_ed_past` now does. It fires ONLY when the stem is in the
  irregular table AND the table's own past forms exclude this word AND the stem
  is not in `DUAL_PAST`, because the same detector produces every REGULAR past
  in the language and a false reject there is far more expensive than a missed
  non-word. Two traps, both paid for:
  the table records one past per verb, so `dream -> dreamt` alone would reject
  the perfectly good "dreamed"/"learned"/"burned"; and HOMOGRAPH verbs have two
  senses with two pasts — `lie` is *lay* when you recline and *lied* when you
  deceive, `wind` is *wound*/*winded*, `ring` is *rang*/*ringed*. Missing `lie`
  rejected "The fact that he lied matters.", caught by `tests/new_patterns.rs`,
  which is precisely why CLAUDE.md says to re-check that report after a tagging
  change. Found by crates/lexi_test chasing a model/engine disagreement.
- **The thesaurus is hard-enforced.** Every lexicon noun/adjective/adverb needs a
  thesaurus entry or the engine's `tests/thesaurus_coverage.rs` fails. The scanner reads
  quoted tokens **naively, including inside comments** — a word in quotes in a
  comment is read as a lexicon entry. Keep example words unquoted in comments.
- **A duplicate key does NOT shadow** — `THESAURUS` maps word → `Vec<WordSense>`
  and pushes, so a word defined twice gets two near-identical senses and
  `lookup` reports both. `no_duplicate_thesaurus_keys` now guards this; when it
  fires, the copy to KEEP is not always the richer one. Some files are
  load-bearing for classification (`animals::entries()` is what makes a word an
  Animal via `living_things::categorized_nouns()`), so check
  `categorized_nouns()` before deleting a copy.
- **Verb-list pollution**: `verbs/sublexicon.rs` holds non-verbs that tag
  V.base. Nouns auto-register from thesaurus headwords; **adjectives do not** —
  a scrubbed adjective with no lexicon home goes Unknown. Scrubbing a pure noun
  can orphan derived forms (removing `skill` left `skilled` Unknown).
- **Candidate word lists over-flag ~2×.** English noun↔verb conversion is
  everywhere. Check each word IN ITS CORPUS SENTENCE before scrubbing — `paste`
  looks like pollution until you see "Paste an authoritative transcript below".
- Verbs load before nouns, so a noun∩verb homograph gets a VERB primary.
- The engine's `src/lexicon/types.rs` enum is a dead stub; the real `WordType` is in
  `src/lexicon/mod.rs`.

## prose_scan

`-- <path> [mode] [maxval]` — **maxval is the THIRD arg**; passing it second
silently sets `mode` and leaves maxval at 400. Modes: `gaps` (default),
`nouncheck` / `adjcheck` (standing lexicon-drift detectors — run these first in
any vocabulary session), `audit`, `metric`, `mfail`, `buckets`.

`gaps` validates the FIRST `maxval` all-known sentences, so vocabulary work
changes *which* sentences are sampled — pass a maxval above the corpus size when
comparing before/after, and prefer reject counts to percentages.

Current: 3625/4016 sentences all-known (**90%**); of those 2902 valid, 723 rejected.
Every past movement, with what moved it, is in `docs/CORPUS_CHANGELOG.md` —
add an entry there (newest first, before -> after) whenever this figure moves,
and update the line above.

What that history teaches about reading the number:

- **A falling valid count is not automatically a loss.** Rule 0-modfr moved it
  -2 and was a precision gain (two bullet fragments had validated through a
  wrong verb reading); 0-premod moved it +2 and was NOT a win (two heading
  splices). The reject checks and the negative ratchet speak to over-acceptance;
  this number does not.
- **When the corpus number is the goal, fix RESOLUTION.** The tagger waves moved
  it +30 and +38; the August log wave's +7 came from two agreement fixes, not its
  391 patterns.
- **Pattern COUNT does not move it.** The 16th wave added 20,411 patterns and
  changed not one sentence. Systematic waves cover synthetic clause shapes; the
  residual rejects are long, messy, proper-noun-heavy prose. Judge a wave by the
  probe it was written against.
- **English vocabulary does not move it.** 10k -> 100k words bought +21 all-known
  sentences; the remaining gap is German quotation vocabulary and `v.`/`vs`
  legal citations.
- **A change to the pool size can only be segmentation or tokenization** (the
  candidate count is computed before any matching) — e.g. the dash fix, which
  added 323 sentences to the pool.

NB `gaps` prints its reject list as a SAMPLE, so diffing two runs' printed lines
reports sentences that did not actually change verdict. Attribute a suspected
regression by stashing the change and re-validating the sentence directly.

## Validation cost is BUDGETED (CLAUSE_BUDGET)

`clause_is_valid` is memoized, but its peels BUILD new strings — the
participial peel splices every span after every noun+participle site, and each
splice is re-peeled — so the number of DISTINCT strings grows exponentially
with the number of sites. Several sentences handed to `validate` as one input
(split_words strips the periods) hit it: twelve bAbI sentences took 24 s, and
each extra sentence roughly doubled it. Found by the grade-5 benchmark, where
Lexi validates a whole story as one sentence.

`CLAUSE_BUDGET` (4,000 distinct analyses per `validate`) caps it near a second.
Sized from measurement: the worst of 1,093 real prose sentences needed 184
(median 6, p99 96). Two properties make it safe, and both must be kept:

- **Every route it cuts is ACCEPT-only** (the two negated calls are `continue`),
  so exhaustion can cost an accept but never invent one. A new branch that
  REJECTS on a `clause_is_valid` result breaks this.
- **Exhaustion is REPORTED** as `ValidationDetails::budget_exhausted` and never
  memoized, so a cut-short `Error` is not mistaken for "ungrammatical". The
  caller's fix is to split the input, not to raise the budget.

Pinned by `tests/validation_cost.rs` (verified to fail with the budget stubbed
out). Probe: `examples/probe_long_validate.rs`.

## Pattern deduplication

`Lexicon::dedup_patterns`, run once at the end of `init_patterns`, drops every
pattern whose (slots, purpose, category) another already has. **It removed
24,388 — 19% of the set** (128,553 -> 104,165), changed no verdict anywhere,
and made matching **27% faster** (282.5 -> 206.5 us/sentence in
`examples/bench_match.rs`). Matching takes the FIRST pattern whose slots fit, so
a same-shaped second one is unreachable by construction; all it ever did was
cost a scan slot on every sentence that does NOT match.

Three things to know:

- **A sweep, not a door check.** A `HashSet` kept on the Lexicon would outlive
  the load and cost more than it saved — one heap-allocated shape per SURVIVING
  pattern against one `Pattern` per dropped one. Measured: peak RSS is flat
  either way (peak happens mid-load), and the sweep costs ~40ms.
- **Insertion-time checking would have missed ten of them.**
  `complex::fix_conditional_patterns` rewrites `purpose` IN PLACE after
  everything is loaded, so two patterns distinct when inserted became identical
  afterwards. Anything that edits `patterns` after the sweep must call
  `dedup_patterns` again; `invalidate_pattern_index` exists for the same reason,
  since `ensure_index` keys on LENGTH and cannot see an in-place edit.
- `tests/new_patterns.rs::no_two_patterns_share_a_shape` holds the line, and
  names the offending pair when it fires.

### Deleting the "unused" waves was MEASURED, and rejected

`examples/probe_pattern_earning.rs` attributes every corpus match to its
authoring module and reports what each SOLELY covers. On 1,500 sentences of real
prose the systematic waves look worthless: `cf7` is 59,337 patterns and matched
8 (3 solely), while `cf6`/`cf3`/`cf4`/`cf5`/`cfx`/`clx`/`ecf` — 38,737 patterns
— matched NOTHING. Deleting those seven was tried and measured:

    patterns   104,165 -> 78,211   (-25%)
    matching     206.5 -> 166.0 us/sentence
    generated_corpus runtime  378s -> 146s   (still GREEN)
    negative_corpus  1 MUST_ACCEPT broke   ("The boy will be very big.")
    new_patterns     1 coverage case broke ("It cost me ten dollars.")
    CORPUS           2491 -> 2484 valid, 753 -> 760 rejected

So it is **not** free: seven corpus sentences and two pinned tests. Each broken
test turned out to hang on a SINGLE pattern inside an otherwise-dead wave
(`cfx_00030`, `cf3_00200`), which is the shape of the whole problem — the waves
are 99.99% redundant and 0.01% load-bearing, and nothing marks which is which.

Note also that the generated-corpus ratchet CANNOT catch this: it only
instantiates patterns that exist, so removing patterns can never fail it. Only
the corpus and the negative ratchet see the loss.

### The size was ENUMERATION, not grammar — and it has been factored

`examples/probe_np_compression.rs` replaced every maximal noun-phrase run in a
pattern with one constituent and counted what was left: 104,165 patterns were
14,812 distinct constructions. The engine was never describing 104k things. It
described ~15k things, once per realization of the noun phrases in them.

**That is now how it is written.** `patterns/noun_phrase.rs` states the
eighteen noun-phrase shapes ONCE, and the six systematic waves compose them with
`Slot::sub(Category::NounPhrase)`:

    patterns   104,165 -> 16,940      (-84%)
    matching     206.5 -> 135.0 us/sentence   (-35%, FASTER)
    corpus        2508 -> 2557 valid, 736 -> 687 rejected
    all four ratchets green

Coverage RISING is the expected result, not a surprise: a composed frame
generalises to realizations the enumeration never got round to writing out.

Four pieces made it work, and three of them are not pattern changes:

- **`Lexicon::flattenings`** hands the agreement walk the flattened analysis of
  a composed match, so a subject inside a sub-span is visible to it. Without
  this the waves HAD to hand-split their subject tables by number — which is
  precisely the cross product that made them enormous. The split is the walk's
  job now. It replaced `reach_ends`, which matched composed patterns on pure
  SHAPE and then skipped `match_slots_resolved` entirely — one `continue` that
  let "The dog see the man." validate through a composed NP. Deliberately one
  agreement walk, not a second copy inside the composed path, or the two drift.
  Capped at `MAX_FLATTENINGS` (12): an ambiguous grammar yields exponentially
  many parses, and a matcher that stalls is worse than one that misses a rare
  reading. `tests/composition.rs::frame_enforces_agreement_through_a_composed_subject`
  pins it; battery `examples/probe_np_feasibility.rs`.
- **The chart (`SubParseMemo`).** Every frame in a wave begins with a noun
  phrase, so without memoizing the sub-parse the same phrase at the same
  position is re-analysed once per frame. This is what separates a parser from
  a matcher that happens to recurse. Measured: one migrated module cost +4.5%;
  the second cost NOTHING (215.8 -> 207.1 us), because it reused sub-parses
  already in the chart. Composition amortises — the early extrapolation that
  said full migration would be 6x slower assumed no memo and was wrong.
- **A span pre-filter for composed patterns.** A flat pattern's slot count IS
  its length filter, and that filter is what makes scanning affordable. The
  first cut of composition had none and ran the recursive matcher on every
  pattern for every sentence.
- **`Lexicon::expansions_for_generation`.** The zero ratchet instantiates every
  pattern, and generation has no words to choose an analysis from, so it needs
  realizations offered to it. Several, not one: the FIRST noun-phrase shape is
  singular, so pairing it with a frame's VerbPl is an agreement error and the
  pattern looks unsatisfiable when it is only mis-realized. The generator tries
  realizations until one validates — the generation-side mirror of the matcher
  trying flattenings until one is licensed.

**What is NOT factored, on purpose:** predicate shapes that are not noun
phrases — adverb stacking, copular complements, modal chains. Those are the
constructions themselves, and collapsing them would lose grammar rather than
enumeration.

## A reading session (2026-12-19)

Fresh short passages fed to Lexi (`crates/lexi/examples/probe_reading_wide.rs`:
a file of blocks, passage line then `question | key,key` lines; each block a
fresh Context). First battery 16/41; after the fixes below 36/41, and a
held-out battery written AFTER the fixes 23/23. The misses that remain are
kept on purpose: each needs a fact the text does not state ("two slices" →
the cake, "picked a full basket" → tomatoes, "taller plants" → they grew,
"closed" → not open). Pinned in `crates/lexi/tests/prose_reading.rs` (five
new cases, each with a control; all fail with the reader changes stashed)
and `crates/lexicon-grammaticae/tests/reading_sentences.rs`.

Engine — three ordinary sentences rejected, each a RESOLUTION bug:

- **0-mon, bare month**: "in May" read the modal. `may` after a temporal word
  (in/by/since/until/during/of/early/last/…) with no verb, adverb or
  auxiliary after it is the month. "It may rain in May" keeps both readings.
  March/August were already fine.
- **0-pastadj**: an -ed adjective/past homograph right after the clause's
  subject, in a clause with no finite verb, is the verb ("The bakery CLOSED
  early", "It closed at noon"). The transitive twin and "opened" were already
  right; `closed` has an adjective primary. Clause = start or conjunction to
  the next conjunction; a copula or linking verb in it leaves the adjective.
- **Elliptical numeral object**: "gave FIVE to his sister", "I have TWO"
  re-tag the numeral NounPl after an action verb when nothing countable
  follows (not after a copula: "she is five"). Compound numerals ("has two
  hundred") are still rejected — a later rule re-tags them Number; untouched.
- Found and NOT fixed (pre-existing): "We left in June the." is accepted via
  `trailing_adjunct` (any ProperNoun object); "They counted to ten." tags
  `ten` Adjective and is rejected.

Lexi — the biggest single cause was the CONTEXT, not a reader: **one
unanswered question dropped the passage** (`context.rs`, kept only for
documents), so every later question failed. A missed question now keeps it;
a statement still ends the session.

- `Passage::parse` claims a **third-person past-tense story** when no
  specialised reader does (`Prose::is_narrative`: ≥2 past clauses in ≥2
  sentences, no I/my/we/you…). Before, "The dog chased the cat…" was logged
  as the user's EVENTS. First-person news ("My brother went home. He was
  tired.") is still a statement — pinned.
- `with_typed_capitals` treated every sentence-initial capital as typed, so
  answers said "the dog chased The cat". Only mid-sentence capitals count.
- Prose reader frames added: clock times ("at nine"), `when does`, sequence
  time from a then/later marker ("after the fox left" — the `until` clause of
  the event before), `how long` (for + duration), `how often` (every/each +
  time noun, frequency adverbs), `how many N did …` (the numeral directly on
  that noun in the event), `who was X for` / `who did … for` (a possessive
  names the person: "for her grandmother's birthday" → her grandmother),
  `what` + finite verb as a subject question, `who/what does X refer to`
  (every clause with that pronoun subject; several referents said as
  ambiguous), `where` with place adverbs, `there` resolved to the place before
  it, the moved OBJECT ("chased the rabbit into a hole" → where did the rabbit
  go), and yes/no `did …` (Yes from an event, No only from a negated event).
  A pronoun question subject matches by agreement (`is_subject`); object
  pronouns are not content words.
- `why` reads a `so` clause's cause from the clause before it.
- A relative clause on the subject ("Customers WHO CAME … found a sign") no
  longer supplies the clause's verb.
- World model: "left his keys IN the kitchen" places the person there (in/at/
  inside only — "on the table" is not being AT it), so a story that OPENS with
  a drop records the thing; `where are` answers plural things.
- Quantities: a give clause records what the recipient GOT
  (`received`), answering "how many did his sister get" without starting her
  own count at zero (still never invented).

The corpus figure was not measured against these changes: `history_files`
was deleted for copyright risk. The replacement, `corpus/` (original prose),
was measured afterwards with them included — baseline in
`docs/CORPUS_CHANGELOG.md`.

## Lingua may override STOCK replies (2026-12-19)

The user asked for Lingua to be able to override default replies, so Lexi
sounds less machine-like; they chose "canned chat only". Probe:
`crates/lexi/examples/probe_lingua_defaults.rs` (Lexi's reply, Lingua's raw
choice, and [LINGUA] when "why?" attributes the turn to it).

- Measured first: Lingua DECLINES almost every turn that got a canned reply
  (10 of 12) — its 21 replies are small talk and it cannot be retrained — so
  overriding alone changes little. Where it does speak it can beat the rules:
  "I am tired." got the goal dialogue's "Do you already have pajamas?" and now
  gets "Would you like to take a break?".
- STOCK (`social::is_stock`): template reflections ("Why are you…?", "What
  makes you…?", "It does sound like…!"), "Noted: …" echoes, "I follow, though
  some words are unfamiliar.", the farewell, and a goal dialogue's opening
  question (`goal_opener`; when Lingua replaces it the goal is DROPPED, or the
  next "yes" answers a question the user never saw). NOT stock: answers,
  readings, sympathy ("I'm sorry to hear…"), "Welcome back!", every "I don't
  know", and the event echo "Got it. …".
- Three wrong overrides the guards now stop, each found by the probe or a test:
  "Bye for now." → "What did you see?" (via the reading path; a farewell may
  only become a farewell); "I feel sad today." → "What are you happy about?"
  (`names_the_feeling`: the feeling or a thesaurus synonym must be in the
  input — this guard runs on the silent path too); "Beth." answering "Do you
  mean Alice or Beth?" → "Nice to meet you, Beth. How are you?" (Lingua sees
  the turn alone; an introduction never replaces anything, and the event echo
  is not stock). Pinned in `tests/lingua_hybrid.rs` and `dialogue_transfer.rs`.
- The rules' own wording: a question nothing answers says "I don't know that
  one." and lists what Lexi can do only on the FIRST miss of a conversation
  (`dont_know`, `Context::misses`); later misses rotate three plain forms. "That
  parses fine, but…" is gone (grammar talk in a chat). Farewell: "Goodbye! It
  was nice talking with you." The "Noted: …" echo swaps person in its object
  ("you finished YOUR exams"), presentation only.
- Found, not fixed: "My dog chewed my shoes." is objected to by the sense
  checker ("'shoes' isn't edible") — chewing is not eating.

## Sermo replaces Lingua (2026-12-19 – 2026-12-20)

The user asked for a new model to replace Lingua, which could not be
retrained. Their choices:
- **Job:** both plans and its own text, validated.
- **Data:** synthetic plus open data. They chose SODA, Topical-Chat and
  OASST1. The non-commercial dialogue sets were ruled out, because the repo is
  GPL.
- **Size:** under 100 MB.
- **Lingua:** replaced only after Sermo wins.

Procedure and numbers: `experiments/sermo/README.md`.

- **What decided it.** The finished model (validation perplexity 4.4) scored
  WORSE on plans than its 4,000-step checkpoint. Beam search over open-dialogue
  style finds "Why do you like it?" and "Why did you do that?" first. Plans
  only became competitive when Sermo SCORED filled templates instead of
  generating. Even then mean log-probability chose the generic plan ("What
  did you see?" over "Did you and Ada enjoy rowing?"), so tiers by slots
  filled come first. Rare held-out names drag scores down, hence the per-slot
  floor credit.
- **Slot words come from the engine's tags, not from capitals.** Before that,
  "Today" became a person and "these" and "someday" became activities.
  `plan_fits` gained cue tables, one per plan. Before them, "What did you
  learn?" answered "I'm Imogen…" and "What would you rather do?" answered
  "I'm not sure what to cook".
- **Free-text guard holes found by measurement**, each pinned in
  `sermo_reply` tests or `tests/sermo_hybrid.rs`:
  - "What do you?" was accepted; it was an engine bug (below).
  - "I'm sorry to hear that." answered "I aced my maths test!".
  - "Yeah, you look it. What do you want?" replaced the goal opener "Do you
    already have water?". That broke the kitchen continuity case in
    `dialogue_benchmark`, and Lexi can't see the user.
  - "Yes, they are very friendly dogs." replaced "Noted: a gizmo is a dog."
    This broke seven learning tests and invented a fact. Hence the no-claims
    rule, and free text never answers a question or replaces a "Noted:" echo.
  - "Why did you do that?" answered "I baked bread for the first time."
- **Engine fixes found by Sermo's replies.** Tests run in both directions, and
  the negatives behave the same with and without each change:
  - "What do you?" / "Why eat they?" were accepted by `q_what_are_pronoun`,
    which is now licensed to the elliptical do-question.
  - "What kind of music do you like?" (a wh-noun with a PP).
  - "That sounds hard." (a singular demonstrative before a linking-verb
    homograph is pronoun + verb).
  - "fun" as a mass noun.
  - "I hope you can rest." ("you" after a verb of thinking opens a clause).
  - "How long have you been playing the piano?" (perfect progressive and
    how-long frames).

  The ratchet generator learned these: "how long", "do" after a wh-PP, and a
  subject pronoun that agrees with the operator. It found that
  "how long have a teacher 's boy" passes only in its spaced possessive form.
- **Removed with Lingua:**
  - `lingua.rs`, `lingua/selector.rs`, `answer/lingua_read.rs`;
  - the `lingua` feature and the `zip` dependency;
  - the `:lingua` and `:raw-lingua` commands;
  - `experiments/lingua` (101 MB) and the synonym exporter.

  Moved or replaced:
  - Hermeneia's `answer_rank.bin` moved to `experiments/hermeneia/`.
  - `activities.txt` moved to `experiments/sermo/`.
  - Lingua's held-out wordings are frozen in
    `experiments/sermo/lingua_heldout.txt`. The synthetic data regenerates
    byte-identical.
  - The passage reading "X likes Y." used to need Lingua's confirmation and
    otherwise hedged with "According to the passage, …". It now states the
    answer, with the passage as evidence.

## Corpus triage, noun-verb heads (2026-12-22)

The 86 corpus rejects were triaged (80 NOMATCH, 6 ISSUE). Most of the
recoverable ones were one shape: a noun phrase's head that the lexicon knew
only as a verb ("its supports", "a stream of bubbles"), or a clause's verb
read as a plural noun. What fixed them, and what each carries (measured by
switching it off; see "Measuring a rule" below):

- **Lexicon, not rules, did most of it.** 365 verb-only base words got noun
  readings (`homograph_nouns.rs`, fourth sweep). They were selected from
  Sermo's `dialogues.txt`: at least 30 uses, and at least 10% of them, right
  after an article or possessive. Then each was reviewed by hand. 93 were
  excluded: adjectives (`dry`, `smooth`), names (`ford`, `harry`),
  profanity, and verbs whose "noun" use is idiom (`await`, `invite`).
  `ADVERB_NOT_PLURAL` gained `always`, `sometimes`, `upstairs`…: bulk
  import had made "always" a plural of "alway", which blocked a rule
  ("He always let me win") without the reason being visible in the tags at
  rule time.
- **Dual participles.** Verbs with an irregular participle and a regular one
  ("showed/shown", "proved/proven", "worked/wrought") list both in
  `PAST_PARTICIPLES`, so "had showed" and "had worked" are no longer
  rejected. Pinned in `perfect_tense_requires_the_past_participle` and
  `irregular::tests::a_regular_past_is_also_a_participle`.
- **Resolver.**
  - 0c-det: "that" + adjectives + noun after a verb or preposition is a
    determiner.
  - 0c-all: "all that rain".
  - 0c-comp: "argue that young children are…" opens a clause.
  - `resolve_phrase_heads`, which runs late:
    - L1: an article, then a verb-tagged final head becomes a noun.
    - L3: "do not" + a bare verb + its object noun ("Don't throw water on it").
    - L4: a singular subject + an -s word at a clause start is subject + verb.
  - A preposition version of L1 (L2) was written, measured and deleted. Once
    the heads have noun readings, earlier passes already settle them.
- **Validator.**
  - `check_demonstrative_agreement` covers "that" + a plural that ends the
    sentence. Only sentence-final: "I hope that prices in Europe fall" is a
    clause.
  - Bare "be" counts as a main verb after "do not". "Do not be careless" had
    been rejected all along; "do not is" still is.
- **Licensing.** `imper_donot_*` and `imper_do_*` now require a literal
  "do (not)". Unlicensed, "Run quickly eat the cake." validated. The
  generator writes "do not (be)" for them.

Result on the corpus probe: 86 → 76 rejects, none newly rejected.

**Measuring a rule.** Gate it behind a temporary env var and diff the tags,
the tag tests and the corpus probe with it on and off. Gate the RULE's own
loop: a script that wrapped "the first `for i in 0..` after the comment"
silently gated a different loop. 0c-all and 0c-comp then looked redundant.
Check that the gate bites (a test should fail) before trusting a "no
difference".

Left open (pre-existing, measured):
- "stayed in that little cottage" tags `in` as an Adjective and `that` as a
  Conjunction (it needs a linking verb, "that" and an adjective).
- "than run" and "came here to run" tag `run` as a noun.
- "Touch the stoves." validates via `q_are_det_noun_pl`.
- "All that glitters is not gold." and "The upstairs is cold." are rejected.
- Imperative "do not" patterns cover only Det + singular noun ("Do not eat
  the cakes" is rejected).

## Planetary pack: moons and dwarf planets (2026-12-22)

`planetary_science.pl` grew from the eight planets' classes to the Sun, the
five IAU dwarf planets (Ceres, Pluto, Haumea, Makemake, Eris) and 33 major
moons: `orbits/2`, `orbital_region/2`, `has_moon/2`, `moon_count/2`,
`largest_moon/2`, plus `noun_kind` and `common_name`. Lexi asks them through
new forms in `answer/knowledge.rs` (what does X orbit, where does X orbit,
what are the moons of X, how many moons does X have, the largest moon of X).

- `moon_count` is stated only where it is settled. The giants keep gaining
  small moons, so "How many moons does Saturn have?" stays unanswered rather
  than stale. `has_moon` lists major moons; the reply says "are" only when
  the count shows the list is whole, otherwise "include". "What are the
  moons of Venus?" falls back to a stated count of 0, never to absence.
- A named body is its own subject. Before, "What is Neptune?" answered "A
  neptune is a planet." Capitalised `common_name` is NOT the signal: 514
  pack entries capitalise common nouns ('Bicycle'), and trying it broke "What
  is a bicycle?". The signal is an `orbits` fact.
- Moon names that are common nouns (titan, rhea, phoebe, hydra) must not
  capture the noun: `noun_kind` is refused when the question used "a"/"an"
  and the noun is a named body. Hydra, Styx and Proteus get no `noun_kind`
  at all (the myth, and the dictionary's serpent, are as likely); their
  relations still answer. Earth's Moon has none either, so "What is a
  moon?" stays the taxonomy's answer.
- Pinned in `crates/lexi/tests/event_dialogue.rs::moons_and_dwarf_planets`;
  it fails with the article guard stubbed.
- Open: "What is a dwarf planet?" falls to the taxonomy's `planet`, which has
  no dwarf-planet node.

## Eternity-port engine fixes (2026-12-22)

Porting the plan machinery to Aeterna (the Eternity Edition) meant replaying
477 turns through Lexi's guard, and the guard asks the engine whether each of
Sermo's proposals is English. Ordinary sentences were refused. Each was
probed with `probe_why` (verdict, tags, matches, issues) and a control that
differs in one slot.

Lexicon (bulk-import residue):
- `imogen` was a common noun; removed, so the name resolves ProperNoun.
- `yoga` was in the polluted verb list ("practice yoga" read as two verbs).
- `favourite`/`favorite` had no adjective reading; added, with thesaurus
  entries. "It is my favourite." keeps the noun.

Resolver:
- 0-mention: "What do YOU mean?" keeps a pronoun as PronounSubj.
- 0-like: a STRANDED like after QW + be-form is a preposition ("What was it
  like?"); after a do-form it stays the verb ("What do you like?").
- 0-advverb: subject pronoun, adverb run, then a noun∩verb homograph with no
  finite verb after it is the verb ("I really LOVE rowing").
- 0-linkthat: "THAT SOUNDS fun." held that=Determiner and sounds=NounPl in
  place, each waiting for the other; the pair is retagged together before a
  linking verb with no later finite verb. "Those sounds fun." still rejects.

Constructions (all checked against literal words or by re-validation):
- `interjection_lead`: an interjection or discourse word, a comma, then a
  remainder judged in full by `validate` ("Oh, how was it?"). Questions
  included, unlike the comma route. Accept-only.
- `zero_that`: sure/glad/afraid/sorry/... + a subject pronoun after a
  be-form: insert "that" in the original text and re-validate. Accept-only.
  This moved the corpus (181/75).
- `soc_wh_do_v_to_v_*`: "What do you like to cook?" (licensed: a do-form and
  "to").
- `soc_wh_be_up` ("What's up?", licensed to "what … up") and
  `soc_wbe_ing_prt` ("What is going on?", who/what + a real particle). The
  generator writes "up" for a final adverb after QW + be.
- `soc_upto_*`: "What have you been up to (lately)?", licensed on "been up
  to" with the operator agreeing with its pronoun; the generator writes the
  idiom whole.
- `soc_wh_made_v_to_v_*`: "What made you decide to go (sailing)?", licensed
  on a causative and "to".

Pinned in `tests/eternity_sentences.rs` (tags for the resolver and lexicon
fixes, verdicts for the constructions); 15 negatives in `negative_corpus.rs`.
Aeterna's Prolog slot tagger mirrors 0-linkthat (`aeterna_linked/2`).
Known and left alone: "Yeah, I know." validates only by reading yeah as a
do-operator.

## Aeterna's knowledge, the species article, the koala (2026-12-22)

- `answer::dictionary::explanations` returns every wording `explain` could
  give (the second fact joined with "and", or as two sentences), each
  sentence accepted by the grammar engine. `eternity_aeterna defs` writes
  them for every explainable noun (4,380) to the Eternity Edition's
  `prolog/aeterna_definitions.pl`, where Sermo chooses the wording; the
  Eternity parity test fails if that file is stale.
- `subject_for` said "Gorilla is the largest living ape": a gloss opening
  with "the" got the bare word, which reads as a name. A SPECIES (the
  concept graph puts the word under animal) now gets "The gorilla"; every
  other "the" gloss stays bare ("Courage is the ability …"). Countability
  could not decide it: the engine counts caviar, importance and smoke.
  Pinned by `consult_tests::a_species_keeps_the_article`, which fails with
  the rule stubbed out.
- The zoology pack put the koala in Macropodidae (subfamily Macropodinae)
  and stated `same_family(kangaroo, koala)`. The koala is the one living
  member of Phascolarctidae; fixed, and the two "same" facts removed.
- Intellectus (lexi_test, uncommitted until now): `src/intellectus.rs`
  (vocabulary, sequence format, f16 export, a plain-loop reference forward
  pass), `examples/intellectus_data.rs` (tokenizer and train/valid splits
  from the Eternity corpus) and `examples/train_intellectus.rs` (Burn,
  `--features intellectus-gpu`). Every validation exports the weights and
  checks them against the reference before keeping them. Data and weights
  live under the gitignored `crates/lexi_test/data/intellectus/`.

## The apes, and Aeterna's reasoner (2026-12-22)

- "Is a chimpanzee an ape?" was "I don't know either way": the taxonomy had
  no `ape`, though the dictionary defines one as "a large tailless primate
  such as a gorilla or chimpanzee". `ape` is now filed under `primate`
  ONLY, and gorilla, chimpanzee, bonobo, orangutan and gibbon under `ape`.
  Filed under `mammal` and `animal` as well, `ape` joined those partitions
  and the reasoner earned "nothing is both a human and an ape", which is
  false; through `primate` it is still a mammal and an animal. Pinned by
  `turns.rs::the_apes_are_apes` (fails without the change; controls: a
  monkey and a human are not refused as apes, an ape is a mammal).
- `ConceptGraph::shipped_concepts` lists the taxonomy's concepts.
  `eternity_aeterna concepts` exports the graph (each concept's neighbours
  in the graph's order, the exclusive groups, mass nouns, filed words,
  irregular plurals) to the Eternity Edition's `prolog/aeterna_concepts.pl`;
  `eternity_aeterna isa-cases` prints `Reasoner::is_a(..).explain()` on every
  pair of categories plus a fixed sample, the oracle for its Prolog port.

## Intellectus: evaluation, the Ada port, knowledge answers (2026-12-23)

- `evaluate_intellectus` (lexi_test): greedy readings of the held-out set,
  per family: exact, verdict (the first clause) and the constant-verdict
  baseline. v1 (40,000 steps): ALL 46.6% exact, 54.0% verdict, baseline
  35.8%. Strong on templated families (technical 100%, snli 72.6%); at or
  below baseline on relative clauses, ellipsis, coordination,
  contradictions and paraphrase. Its misses: the right template filled
  wrongly (both interpretations the same sentence), names swapped, words
  broken ("consudict").
- `Model::step` / `greedy`: a key/value cache, pinned to the reference
  `log_probs` distribution at every position
  (`cached_steps_give_the_reference_distribution`; comparing only the
  chosen tokens missed a broken position embedding). The argmax is over
  log-probabilities summed as the Ada port sums them.
- `eternity_intellectus` is the oracle for the Ada port (eternity
  `tests/intellectus_parity.sh`): 211 readings identical.
- Knowledge answers, the owner's decision: Intellectus reads the question,
  Aeterna's rules fetch the facts, Intellectus words the answer.
  `eternity_aeterna intellectus <eternity>` writes the data
  (intellectus/data/knowledge.*) and the exact fact text Aeterna hands over
  (prolog/aeterna_intellectus.pl); every answer must pass the validator.
  `intellectus_data` takes INTELLECTUS_VOCAB to keep the vocabulary, so the
  run resumes from v1 (v1 kept as intellectus_v1*.bin).
- `lexicon::irregular_plural_of` (singular -> irregular plural). Neither
  `plural_form` nor `make_plural` consults the irregular table ("mouses").
- Intellectus v2 (v1 resumed on the widened data with the knowledge
  families, 12,000 more steps; held-out reading loss 0.1675): EVERY
  held-out line (36,181, not 100 per family, so the baseline differs from
  v1's): ALL 53.7% exact, 59.1% verdict, baseline 28.4%. Knowledge
  grounded_answer 77.3%, question_reading 78.6%; still 0% on relative
  clauses and coordination, under baseline on contradictions and
  comparatives. Readings in data/intellectus/eval_v2.tsv.
- The engine bugs found writing the answers, FIXED (probe:
  `examples/probe_knowledge_answers.rs`; pinned in negative_corpus.rs):
  - a/an before herb-: the prefix "herb" swallowed herbivore, herbicide.
    herb- is now DIALECTAL (`utils::article_is_dialectal`): the validator
    accepts either article before the family; the writer
    (`starts_with_vowel_sound`) says "an herb", "an herbal", "a herbivore".
  - "No." is an abbreviation only before a number (`NUMBERED_ABBREVIATIONS`,
    also no/vol/pp/fig; the markdown reader keeps its own copy):
    "No. A boy is a mammal." is two sentences.
  - Embedded questions: `trailing_embedded_question`, accept-only. A head
    ending in a question-taking verb (`QUESTION_COMPLEMENT_VERBS`, gated on
    the word, optional object pronoun: "tell us where") +
    where/when/why/how/whether/if + a complete clause; both halves must
    stand alone. what/who/which are left out (gapped bodies; they ride
    the free-relative object reading). "…does not say what X eats" still
    passes only through `trailing_adjunct`.
  - Bare compound predicate ("Its habitat is eucalyptus forest."):
    `bare_compound_predicate`, accept-only, re-judged without the
    modifier, which must have NO verb reading ("Booze is drink alcohol
    heavily." stays rejected). Tried first as an optional NounSg slot in
    prose_predicative: optional slots fill GREEDILY, so it took the head
    and "Astonishment is great surprise." stopped matching. Do not add an
    optional slot directly before a required slot of the same tag.
  - bovine (farm animals) and bass (fish) got noun readings and thesaurus
    entries; both were adjective-only.
- Lexi wrote a/an from the first LETTER in eleven places (reasoning,
  concepts, world, answer, knowledge, dictionary, recall, goals,
  practical, clues, the exporter): all now call
  `utils::starts_with_vowel_sound`. lexicon_disciplina keeps its letter
  test (it does not depend on the engine). The definitions export gained
  university, unicorn, hour, herb, ukulele, user, utensil (each was
  "An university…", rejected and dropped).
- Eternity: `ar_vowel` (prolog/aeterna_reason.pl) ports the engine rule;
  `eternity_aeterna isa-cases` emits `ar_vowel_case` for every concept
  plus the tricky words. data/defs/concepts and the Intellectus knowledge
  data were regenerated; the herbivore answer is "is a herbivore, so it
  eats plants" again (v2 was trained on "feeds on plants").
- Why v2 fails whole families: the held-out words (Priya, Felix, goose…)
  occur ONLY in held-out examples, and training used 7–22 names and 7
  animals, each thousands of times (train loss 0.01 against held-out
  0.17). It memorised the names instead of learning to COPY, so it broke
  every unseen one ("The cat bit the goose' is a noise."). The fix is in
  the corpus (eternity intellectus/corpus/build.pl `ic_vary`): every
  TRAINING example takes its names from a 168-name pool and, in
  relative_clauses, its animals from a 50-animal pool, by a hash of the
  example. The held-out set is byte-identical, so v3 is measured on v2's
  test (except knowledge, whose answers were regenerated).
- v3: resumed from intellectus_v2_best.bin, vocabulary kept
  (INTELLECTUS_VOCAB), LR 1e-4, 16,000 steps. v2's files are kept as
  intellectus_v2*.bin, train_v2.log, heldout_v2.tsv.

## Intellectus v3 data, exact arithmetic, porting turns to Aeterna (2026-12-23)

- v3 drops the grounded answers (the owner's decision: Intellectus only
  understands; deterministic engines answer; Sermo communicates) and adds
  reading tests: SQuAD 2.0 (CC BY-SA 4.0) and BoolQ (CC BY-SA 3.0, trained
  on LOCALLY only; not redistributed in Eternity, see its DATA.md).
  `intellectus_data` REPEAT gives squad 1, boolq 2. `train_intellectus`
  buckets rows by length within chunks of 64 batches, then shuffles the
  batches: 1.26 -> 0.52 s/step (padding was most of the work). v3 actually
  runs 20,000 steps at LR 1e-4 from v2_best.
- Arithmetic, found in an Eternity conversation ("What is 2 + 2?" -> I don't
  know): the CAS now evaluates EXACTLY (`math/calc/exact.rs`, fractions of
  checked i64, i64::MIN refused) so Lexi and Aeterna's Prolog take identical
  steps. Lexi bugs fixed and pinned (`turns.rs::arithmetic_in_words`):
  parentheses dropped by the tokenizer; 10/0 answered 0; "Is 2+2=4?"
  answered "is = 1"; "three hundred" read as "3 100"; worded claims called
  "too large"; NaN called "too large"; 0^-1 and 1/(1/0) not caught as
  division by zero. `eternity_aeterna math-cases`: 2,683 cases.
- The user's name (`user-cases`, 570 dialogues), bugs fixed and pinned in
  `remember_me_is_answered_from_memory`: the LATEST name wins on every route
  (`Context::about_user` read memory first); "whats my name" skipped the
  introduction; "I'm Joey and I like chess." lost the name (the introduction
  was stored after the follow-up returned).
- Tastes (`turn-cases`): only "do you like X" was read as a question about
  Lexi's tastes; "Is there any kind of music you like?" drew "I don't know
  either way." `conversation::asked_taste` reads every form; a clause is not
  a thing ("do you like to read"). Pinned: `tastes_are_answered_in_every_form`.
- "What is the meaning of X?" never worked: the frame "what is the" matched
  first and left "meaning of X". Fixed in `text::extract_topic`; pinned:
  `the_meaning_of_a_word_is_its_definition`. Found by `def-cases`.
- `eternity_aeterna defs` now exports EVERY word Lexi can define: short
  explanations (4,772) and the full entry (14,260, `try_definition`), every
  part of speech. `quoted` escapes newlines (an entry spans lines).
- Lesson from the Eternity work: a scripted TUI test must not share the
  user's data directory. `sermo_chat` reads AETERNA_HOME for saves and
  transcripts; a test once loaded, renamed and cleared a real conversation
  (restored from its transcripts).

## Sermo out of Eternity; the synonym order (2026-12-23)

- The owner removed Sermo from Eternity (only there: Lexi keeps it). Eternity's
  `sermo/` became `chat/`; the shared Ada is `Intellectus.Network` /
  `.Vocab` / `.Reader`; the program is `aeterna_chat`. Aeterna says the first
  plan of the fullest tier in rule order, where Lexi lets Sermo choose by
  likelihood. So `eternity_aeterna` gained `plan-cases` (fit and candidate
  lines only), and `defs` puts `dictionary::explain`'s own wording first.
  With no model to choose, Lexi joins facts with a full stop ("It is a kind
  of ungulate. Like all mammals, …").
- Engine bug, found by that export: `WordNet::symmetrize` added the reverse
  synonym/antonym edges in HashMap order, so a word's list changed from
  process to process ("dark, sad" / "sad, dark" for gloomy), and so did every
  definition built from it. The additions are now sorted. Pinned:
  `symmetrized_lists_do_not_depend_on_hash_order` (two tables in one process
  are seeded differently; the test failed before the fix).
- `evaluate_intellectus` takes `INTELLECTUS_FAMILIES` (e.g. `reading`), and
  `crates/lexi_test/tools/score_reading.py` scores reading tests as SQuAD
  does (normalised exact match and F1), plus whether the quoted evidence is
  in the passage, unanswerable recall/precision and BoolQ yes/no against the
  majority answer.
- `lexi` has no memory-directory variable: a scripted run must pass a scratch
  memory file as its argument, or it saves into the user's memory on exit.
- Intellectus v3 (20,000 steps from v2, LR 1e-4; held-out reading loss 0.1470
  at 4k to 0.1131 at 20k) ships in `experiments/intellectus/` and Eternity.
  Exact readings, v2 → v3: all families 29.9% → 56.0%, question reading
  76% → 81%, reading tests on the original passages 0% → 94.0%, SQuAD 0% →
  0%, BoolQ 0% → 61.6% (majority 59.5%), technical 100% → 75%. Two failures,
  both seen in the readings: on SQuAD it abstains ("does not say") 99% of
  the time, the cheap minimum when half the set is unanswerable; and it does
  not copy rare words (a name in an evidence quote becomes "understand";
  "back up the database" becomes "calibrate the database"). Ideas, untried:
  balance answerable and unanswerable SQuAD rows, and give rare-word copying
  its own drill.

## An Eternity transcript about animals (2026-12-23)

Found by talking to Aeterna, each checked against Lexi on a scratch memory:
- "What do you know about gorillas?" said "I don't know anything about
  gorillas yet" with nothing taught. Recall now steps aside when the
  dictionary defines the word (or its singular), and the definition frames
  take "what do you know about". A taught fact still wins.
- The noun sense of "bear" was listed twice: the same sense authored in
  concrete.rs and nouns/animals.rs. Building the thesaurus merges a sense
  with the same part of speech and gloss (`a_sense_authored_twice_is_listed_once`).
- "What is a bear?" gave the full entry: the short answer's sentence was
  refused because "fur" was ONLY an adjective ("with thick fur" read as
  adjective + nothing). The materials listed as adjectives alone (fur,
  leather, silk, cotton, brass, pearl, …) got noun entries; a resolver rule
  for an NP-final adjective was tried first and did nothing, because there
  was no noun reading to choose.
- "What is a brown bear?" was answered as "bear". A modified noun is now
  explained as a kind of its head, only when every modifier is an adjective
  with no noun reading and not one that changes the kind (fake, toy, teddy…).
- "Is the dolphin a whale?" was an earned No (the mammal partition). Dolphins
  and porpoises are toothed whales: filed under whale; the synonym edge
  dolphin = porpoise (wrong) is gone, and the dolphin's gloss is in words the
  engine tags (toothed, beaklike were not).
- Eternity: "By the way, …" openers, "Do you understand me?", "Can your
  language model talk?", the follow-up after one kind was described, and the
  session announced once.

## Intellectus v4: retelling and conversation (2026-12-23, in training)

The owner asked for one Intellectus that combines v2's and v3's strengths and
can talk: retell an entry Aeterna fetched in its own words, and reply where
its rules are silent. Rules stay first: they work out every answer.

- Two new families. `retelling`: context `Entry: <entry>`, input the
  question, reading the entry in other sentences. `conversation`: a reply
  that is one question.
- Original retellings: `eternity_aeterna.rs` (`retell_animal`,
  `retell_definition`), from the zoology fact line and Lexi's own
  definition, moving only what the entry says (the gloss is kept word for
  word). 4,969 rows.
- Licensed: Wizard of Wikipedia (CC BY 4.0), in Eternity's
  `intellectus/sources`. ~5,000 retellings and ~10,000 questions.
- The guard and the training filter are ONE rule in three copies
  (`prolog/aeterna_ext.pl` `aeterna_retelling_fits`, `convert.py`
  `passes_guard`, `crates/lexi_test/tools/score_talk.py`): no number, name or
  content word the entry and question lack (by stem, or a short allowed
  list), no "I"/"we". Keep them in step. Training only on what passes means
  the model learns what will be said.
- The filter found two errors in my own templates: "a herbivore, so it eats
  plants" (true, but not checkable against the entry: a model that learns it
  says it of a carnivore — the templates now keep "herbivore"), and a stemmer
  that made "lakes" "lak" ("es" is stripped only after s, x, z, ch, sh).
- Rebalanced: answerable SQuAD rows ×3 (v3 answered 99% of SQuAD with "does
  not say"), the technical instructions ×3 (v3 lost them, 100% → 75%).
- Resumed from v3's best, v3's vocabulary, 30,000 steps of 32, lr 1e-4.
- Results (same held-out set): v4 learned to retell (91% of Aeterna's
  entries, 78% of Wikipedia's within the guard) and to reply (98%), and
  gained relative clauses 34 -> 99%, technical 75 -> 90%; but it lost
  copying (comparatives 93 -> 29%, contradictions 96 -> 42%, passive
  100 -> 82%: "Julia stole the bicycle" for "stolen by Arjun"). Not shipped.
  v4.1 resumes from v4 with those families weighted (`weight()`).
- Aeterna now asks Intellectus to retell what it fetched
  (`aeterna_retelling_entry`, `aeterna_retelling_ok`). Its check counts only
  the ENTRY's words (a retelling of "Are bears dangerous?" may not take
  "dangerous" from the question), requires the subject to be named or "It",
  and refuses a list named in part (v4 said "in North America and Europe" of
  the brown bear, dropping Asia: every word faithful, the meaning not).
- The habitat templates wrote "arctic sea ices" and "coastals"; adjectives
  are now areas, mass nouns stay singular, the Arctic takes "the".

## Intellectus v4.2, and why the copying families fell (2026-12-24)

- v4.2: from v3's best, AmbiEnt repeated once (not 4 times), 30,000
  steps; held-out reading loss 0.127. Against v3 on the same set: all
  families 49.9 -> 50.8%, question reading 81 -> 84%, retelling Aeterna's
  entries 0 -> 78%, relative clauses 34 -> 68%, BoolQ 55 -> 65%, indirect
  requests 24 -> 39%; but comparatives 93 -> 31%, contradictions 96 -> 72%,
  passive 100 -> 82%, control 47 -> 39%. It fails the shipping rule, like
  v4 and v4.1 (which weighted those families x3 and gained nothing). The
  owner is trying it in Eternity; v3 stays the committed weights.
- The cause is names, not grammar. The misses replace the input's first
  name with a name common in the new sources ("Sara and Diego both believe
  Priya" for Hana; "Julia", "Alima"), or with "It"/"the woman" in AmbiEnt's
  "It may mean:" frame. By first name, v3 copied 62-100% of each; v4.2
  0-91% (Hana 0%, Ines 0%, Ana 91%). Whether the name is one vocabulary
  piece does not matter (50 vs 56%).
- Weighting the families repeats the same 22 names, so it cannot teach
  copying. v4.3 adds a name-swap drill instead: the same rows with their
  corpus names replaced, consistently, by names the corpus never uses
  (so no drilled input can equal a held-out one).
- Eternity's adapter: Intellectus recalls taught FACTS closed-book once a
  closed-book lesson is seen about 24 times (rank 8 on the top two layers);
  a whole text (the 26-line history) did not fit and is answered by the
  rules from the text.

## Intellectus v4.3: the name drill did not restore copying (2026-12-24)

- v4.3: from v4.2's best, 20,000 steps, with the drill (81,168 rows: the
  comparative, contradiction, passive and control rows x3 and the other
  original rows x1, every name swapped for one built from syllables, never
  a pool, vocabulary or corpus name) and those families' weight 3 -> 1.
  Held-out loss 0.124. All families 50.8% (= v4.2). Against v3:
  comparatives 93 -> 44, contradictions 96 -> 48, control 47 -> 30,
  passive 100 -> 82, reading 84 -> 77, technical 75 -> 53; relative
  clauses 34 -> 100, ellipsis 28 -> 36. It fails the shipping rule.
- The misses still swap names, now for the 180-name training pool
  ("Julia is faster than Ana" for Arjun), and technical steps copy the
  wrong verb ("calibrate the sensor first, and then calibrate the
  sensor"). Three runs agree: the further training moves from v3, the
  worse exact copying gets, whatever the mix. Next: a short, low-rate run
  from v3 itself.
- The ruler senses (king, emperor, monarch) moved from animals.rs to
  history.rs with ruler hypernyms; "What is a king?" no longer follows
  the penguin sense (pinned in turns.rs).

## Intellectus v4.4, v4.5 and the held-out wordings (2026-12-25)

- v4.4: from v3's best, 4,000 steps at 3.3e-5. All families 53.2% (v3
  49.9%), retellings 86% faithful; it lost control (47 -> 28) and relative
  clauses (34 -> 20) to v3. Eternity runs it locally; the weights are not
  committed (it fails the shipping rule).
- Blends of the f16 exports (v4.4+v4.3, v4.4+v3, all three) reached 55.2%
  but none held every family. `train_intellectus` can now start from an
  exported f16 file (INTELLECTUS_START_FROM; `Model::weights`), since a
  blend has no Burn record to resume.
- v4.5: from the three-way blend, 4,000 steps, control drilled x8. All
  families 58.3%; relative clauses 96, instructions 47, ellipsis 55,
  technical 85, retellings 90% faithful; against v3 it still lost control
  (47 -> 29) and SQuAD (53 -> 50).
- Why control would not move: all 71 misses are one verb, "encouraged",
  which the corpus holds out (`ic_heldout_word`); the six trained verbs
  scored 100%. The model read the unknown verb as part of the subject
  ("Amara encouraged Diego is the one expected to ..."). Weighting cannot
  teach a word the data never shows; v4.5.1 drills the RULE with 24 other
  control verbs (`VERB_DRILL`), the held-out verb excluded by assertion.
- `examples/intellectus_gaps.rs` finds such gaps before a run: per family,
  the held-out words and input skeletons training never shows, and (with
  INTELLECTUS_EVAL) the score of gap rows against the rest. Against v4.5,
  eight families scored 0-38% on their gap rows and 100% on the others,
  each a held-out WORDING (`ic_wording(heldout, ...)`, "Held-out wording"
  in families.pl): the because-clause first, "I wonder ...", "Using the
  X, ...", "Everyone knew that ...", "Do you think you could ...", "I need
  you to ...", "Would you be able to ...", and the skill "juggle". The
  model learned the frames, not that a frame can vary.
- The construction drills (`construction_drilled`, for v4.5.2) reword
  training rows with wordings that are neither trained nor held out
  ("Since/As ..., X ...", "I'd love to know ...", "With/Holding the X,
  ...", "It was clear that ...", "Could you possibly ...", "I want you to
  ...", new skills) and keep the reading, so the held-out wording still
  tests the rule. `check_drill` panics on a held-out wording or word.
  SQuAD, BoolQ and PAWS show no such gap: their misses spread over
  thousands of passage words, a matter of size rather than data.

## The safeguards, the teacher and two resolver rules (2026-12-25)

**Safeguards** (the user's decision): the AIs act only in userspace and can
never create an online account, so that neither could go rogue even if a
model behind it grew able to try. The walls stand OUTSIDE the models.
Sermo and Intellectus only write text; fixed rules decide every action.
- Scryer is built with `default-features = false`. Its defaults bring
  `http` (reqwest client and warp server), `tls` and `ffi`. `ffi` can call
  any C function, `system()` among them.
- Disabling features is not enough. The Scryer machine itself still carries
  `shell`, `process_create`, sockets and `open/3`, and `library(os)` only
  wraps `'$…'` system calls that any goal can name. So
  `lexicon_enkyklios::safeguard` reads every text before it reaches the
  machine: each query, `consult_module_str`, and EVERY file of a pack before
  the pack loads (Scryer loads imports itself, past the consult check).
  Anything naming one of those is `Error::Refused` and never runs.
  `tests/safeguards.rs` attacks a real machine with a marker file. It fails
  with the guard stubbed out.
- `lexi::safeguards`: never root, and a request to act online (an account,
  sign-in, purchase, message, search) gets one fixed reply, at the top of
  `reply_inner`, before Sermo can take the turn. Asking HOW is not declined.
  `crates/lexi/tests/safeguards.rs` reads every source of Lexi and what it
  links for socket or process code, and the dependency tree for network
  clients.
- Eternity's walls: `chat.sh` starts Aeterna in `unshare --user --net
  --map-current-user`: the same uid, no network, voice still works.
  `Safeguards` (Ada) refuses root, keeps `:read`/`:learn` inside $HOME
  (realpath, so `..` and links do not escape), and warns at start when not
  walled off. `aeterna_online_reply` gives the same decline, with `:rules
  off` too.

**The teacher** (Eternity `intellectus/corpus/english.pl`): six families of
plain English over every countable noun the dictionary defines. The word
table is written by `eternity_aeterna teacher`, and every sentence shape is
validated per noun and per verb × kind first. Run as a probe, it found two
resolver bugs, now fixed (`tests/phrase_heads.rs`; both tests fail without
the fixes):
- `resolve_be_participle`: right after a form of "be", a participle reading
  that lost to VerbBase/VerbPl ("was lent by", "was read by", "is read every
  day") becomes VerbPast. It is gated on the word's VerbPast reading and on
  what follows. A determiner counts only when "be" is not sentence-initial
  (an inversion).
- `resolve_adjective_verb_after_plural`: an adjective∩verb homograph between
  a plural noun and a determiner, with no finite verb before it, is the verb
  ("The bakers clean the barns").

The generated-corpus ratchet, the negative corpus and the invariance probe
are clean. The corpus scan is identical with and without both rules: 255
all-known, 182 valid, 73 rejected. That differs from the 256/181/75 recorded
in CLAUDE.md, a move that predates these rules and was not attributed today.

## Intellectus v4.5.2 and the 84M growth (2026-12-26)

Exact / verdict on the held-out set, against v3 (49.9% / 56.0%):

| | v3 | v4.5.2 (46M) | 84M f16 | 84M 8-bit |
|---|---|---|---|---|
| all families | 49.9 / 56.0 | 60.7 / 69.1 | 62.6 / 70.0 | 62.6 / 69.9 |
| technical | 75 | 44 | 56 | 55 |
| control | 47 | 42 | 40 | 40 |
| SQuAD | 53 | 49 | 49 | 49 |
| ambiguity (verdict) | 57.6 | 54.5 | 45.5 | 45.5 |
| comparatives (exact) | 93 | 98 | 84 | 83 |
| ellipsis | 28 / 28 | 59 / 90 | 92 / 94 | 92 / 94 |
| pp attachment | 54 / 70 | 58 / 73 | 71 / 86 | 71 / 86 |

- The 84M model is v4.5.2 grown to 24 layers (INTELLECTUS_LAYERS=24,
  INTELLECTUS_START_FROM), 8,000 steps at 5e-5, batch 32, on the v4.5.2
  export: the teacher's families were NOT in it. Held-out reading loss
  0.1204; 8-bit parity 0.0466; the 8-bit file is 87 MB.
- 8-bit costs nothing measurable: within one item of f16 in every family.
- It fails the shipping rule: below v3 on technical, control, SQuAD,
  ambiguity, figqa (94 vs 99 verdict), contradictions (95 vs 96) and the
  original figurative set (98.9 vs 100), and short of the 75% goal. Its
  weights are not committed. Talk (score_talk): retellings 89% faithful,
  conversation fits 99%, WoW retellings 80% faithful.
- Depth bought ellipsis, pp attachment, pronoun reference and BoolQ; it did
  not touch control or SQuAD, the size-of-data families. The next run
  should carry the teacher's export.

## Intellectus v6.1: the 84M model with the teacher (2026-12-26)

v6.1 resumed the 84M model (`intellectus_v6_84m_best`) on an export that
adds the teacher's six families (30,906 rows, x3; 948,787 rows in all, the
vocabulary kept). 8,000 steps at 4e-5, batch 32; held-out reading loss
0.1190 (84M: 0.1204). 8-bit: 87 MB, within one item of f16 everywhere.

| | v3 | 84M | v6.1 f16 | v6.1 8-bit |
|---|---|---|---|---|
| all families (exact / verdict) | 49.9 / 56.0 | 62.6 / 70.0 | 65.3 / 72.2 | 65.3 / 72.1 |
| without the teacher's families | 49.9 / 56.0 | 62.6 / 70.0 | 60.8 / 68.6 | 60.6 / 68.5 |
| technical | 75 | 56 | 25 | 23 |
| passive | 100 | 100 | 91 | 91 |
| control | 47 | 40 | 39 | 38 |
| SQuAD | 53 | 49 | 48 | 49 |
| idioms | 53 | 61 | 73 | 73 |
| ambiguity (verdict) | 57.6 | 45.5 | 60.6 | 60.6 |

The teacher's own held-out families: absent 95, number 93, polarity 91,
modifiers 84, voice 82, roles 72 (exact). Retellings 92% faithful.

It fails the shipping rule, and the misses are one failure, COPYING a word
the training rows did not put in that slot:
- technical: the held-out set is one WORDING, "First A, then B." (trained:
  "A before you B", "B after you A"). The 75 misses spread over every first
  step; v6.1 copies B into both slots ("This is an instruction to calibrate
  the sensor first, and then calibrate the sensor"). "back up" is trained.
- passive: "got stolen by Amara" -> "The bicycle stole the bicycle" (the
  held-out "got" passive; the teacher's voice rows put a noun phrase in
  both slots).
- control: "encouraged", the held-out verb, as before.
The teacher's thousands of "the NOUN ... the NOUN" rows taught the model
to fill a slot from the nearest noun phrase, which a held-out wording
then exposes. The next data fix is a drill of the kind that held the
other held-out wordings (`construction_drilled`, `VERB_DRILL`): the
two steps in other order wordings ("A, and then B.", "Step one: ... Step
two: ..."), and an adverb in the passive ("was quietly stolen by"), never
"First" or "got" themselves.

## Resumable training and Lexi's network wall (2026-12-26)

The desktop ran out of GPU memory during the v6.1.1 run and fell over; the
run survived by luck. A crash would have cost everything since step 2,000,
and `INTELLECTUS_RESUME` restores weights only (no optimizer, no step).
- `train_intellectus` saves the whole run every `INTELLECTUS_SAVE` (500)
  steps to `data/intellectus/resume/`; the same command with
  `INTELLECTUS_CONTINUE=1` goes on from there. Other settings or data are
  refused, and so is a new run over an unfinished one. Checkpoints and
  exports are written beside the old file and renamed over it. Measured on
  the CPU with a tiny model: a run killed with -9 after step 60 and
  continued ends with exports identical byte for byte to an uninterrupted
  run. Not yet run on the GPU. For the 84M model a save is about 1 GB, and
  2 GB for a moment while the old one is still there.
- `lexi::safeguards::wall_off`: at start Lexi moves itself into its own user
  and network namespace (what `unshare --user --net --map-current-user`
  does for Aeterna), so the kernel holds the wall however Lexi is started.
  Where the system forbids it, Lexi says so and runs on. Services behind a
  socket FILE (sound, session bus) stay reachable. `tests/safeguards.rs`
  looks at the running binary's interfaces, and fails with the call removed.

## Intellectus v6.1.1: two steps in order, and what it cost (2026-12-26)

v6.1.1 resumed v6.1 on an export with two new drills (`construction_drilled`):
technical steps in other order wordings (x6) and an adverb in the passive
(x1). 6,000 steps at 3e-5, batch 32; held-out reading loss 0.1187 (v6.1:
0.1190). Scored on the same 3,336 questions, 8-bit:

| | v6.1 | v6.1.1 |
|---|---|---|
| all families (exact / verdict) | 65.3 / 72.1 | 67.8 / 74.4 |
| technical | 23 | 93 |
| relative clauses | 90 | 99 |
| contradictions | 90 | 97 |
| passive | 91 | 88 |
| questions | 42 | 30 |
| pp attachment | 72 | 64 |
| idioms | 73 | 67 |

- 162 questions gained, 79 lost; without technical 92 against 79.
- The technical drill worked: "First A, then B" is held out and is read.
- The passive drill did not: "The car got sold by Amara" is still copied
  ("The car got sold the car"). One copy a row against technical's six.
- The losses sit on held-out wordings. All 12 lost questions open with "I
  wonder", the idioms with "Everyone knew that"; some readings are nonsense
  ("You used the bike. to fix the bike.").
- It missed the bar set before scoring (technical and passive both fixed, no
  family down more than about 5 points) and ships by the owner's decision,
  for its higher overall score. Next: keep technical, raise the passive
  drill, and add embedded-question wordings that are not "I wonder".

## Intellectus v7 to v6.3: what failed, and a gentle fine-tune (2026-12-28)

The bar for every run: above v6.1.1 on the same 3,336 held-out questions
(67.8% / 74.4%), the 8-bit file at most 98 MB, Ada parity, Eternity's
tests, recall after `:learn`.

- v7, from scratch at 576 x 27 (96 MB): 57.9% exact.
- v7.5, v6.1.1 and v7 distilled into one (`INTELLECTUS_TEACHERS`): 65.5%.
  Its held-out loss fell below v6.1.1's while its answers stayed worse, so
  checkpoints are now scored by their answers (`INTELLECTUS_KEEP_EXPORTS`).
- v6.2, v6.1.1 fine-tuned with five weak families at 30% of the rows
  (`INTELLECTUS_FOCUS`, `INTELLECTUS_FOCUS_SHARE`) and LR 5e-5: 57.5% at step
  1,000, forgetting what it knew (contradictions 97% to 43%). Stopped.
- v6.3, the same five (idioms, questions, pronoun reference, PAWS, pp
  attachment) at 10% and LR 1e-5, 4,000 steps planned, scored every 500:

| step | exact | verdict | held-out loss |
|---|---|---|---|
| 0 (v6.1.1) | 67.8 | 74.4 | 0.1187 |
| 500 | 65.7 | 72.4 | 0.1197 |
| 1000 | 66.9 | 73.9 | 0.1205 |
| 1500 | 68.7 | 75.5 | 0.1202 |
| 2000 | 66.5 | 73.2 | 0.1192 |

Step 1,500 ships; the run was stopped at 2,000. The loss again does not
pick the checkpoint (2,000 has the lower loss and the worse answers).

- Gained: questions 30 to 68, idioms 67 to 77, BoolQ +4, english_roles +4.
  Lost: comparatives -7, pronoun reference -6, relative clauses -5,
  contradictions -4, PAWS -4, control -3. 112 questions gained, 82 lost.
  Without questions the two are level (69.2 against 69.0 on the rest).
- Idioms lose on dropped or garbled names, and on a wording mismatch: the
  training rows carried "; it is not meant literally." and the held-out
  ones do not (the reworded rows now strip it).
- Ada parity 211 of 211; Eternity's suites pass on Scryer and adaprolog;
  the rules-on session is unchanged. Recall after `:learn`, rules off, one
  sample: "What is Mira's job?" gave "Mira works in Leeds. She works in
  Leeds." (v6.1.1: "Mira is a nurse. She works in Leeds.").
- Next, the owner's decision: idioms, figurative, word senses, control
  and pronoun reference (the original families) are deterministic, from
  tables in Eternity's rules, and leave the model's training.

## Intellectus v6.4: five families to rules (2026-12-28)

The owner moved five families out of the model and into Eternity's rules:
the original idioms, figurative, word_senses, control and
pronoun_reference (not winogrande). The rules
(`prolog/aeterna_readings.pl`, tables in `aeterna_reading_tables.pl`)
read a statement, in order: sarcasm from context, pronoun reference,
control, idioms, figures, word senses; a question is never theirs.

- `intellectus_data` gains `INTELLECTUS_DROP=source/family,...`: the
  families leave training and validation; heldout.tsv keeps them so the
  same 3,336 questions are scored. `evaluate_intellectus` gains
  `INTELLECTUS_HELDOUT=<tsv>` to score any set of 5-column rows.
- **The held-out rows flatter the rules.** They come from the templates
  the tables were taken from, so the rules read 100% of them (461 firings,
  99.8% right, one outside the five: a figqa metaphor). The honest number
  is a fresh set: 85 sentences across the five plus 15 controls the rules
  must leave alone, split alternately into dev and test; tuned on dev
  only. Rules then model: dev 95%, test 85% (33 of 33 firings right, no
  control fired); v6.3 alone 30% / 32%. Two of the test-set misses were
  bugs (fixed and reported as test-found); the rest are coverage ("under
  the weather", "Time is money", "first date", a pronoun the tables do
  not settle).
- v6.4 is v6.3 fine-tuned without the five (831,161 rows; focus on
  questions, PAWS and pp attachment at 6%), LR 1e-5, 3,000 steps:

| step | exact | verdict | rest (n=2,872) | the five, model | held-out loss |
|---|---|---|---|---|---|
| 0 (v6.3) | 68.7 | 75.5 | 68.9 | 67.6 | 0.1200 |
| 500 | 68.8 | 75.5 | 69.1 | 67.8 | 0.1195 |
| 1000 | 68.6 | 75.0 | 69.3 | 65.2 | 0.1197 |
| 1500 | 68.4 | 74.6 | 69.0 | 65.2 | 0.1196 |
| 2000 | 69.3 | 75.3 | 69.7 | 67.6 | 0.1192 |
| 2500 | 69.1 | 75.1 | 69.6 | 66.1 | 0.1188 |
| 3000 | 68.6 | 74.8 | 69.3 | 65.0 | 0.1186 |

Step 2,000 ships (rules first: 73.9% on the held-out set). The loss
again does not pick the checkpoint. Dropping the five helped the rest a
little (+0.8), not much: gains in questions (+8) and comparatives (+11),
losses in technical instructions (-8), BoolQ (-8), SQuAD (-4), PAWS (-3).
- Ada parity 211 of 211; Eternity's suites pass on Scryer and adaprolog;
  the rules-on session is unchanged; recall after `:learn` with the rules
  off kept Mira's job, which v6.3 lost.
- Aeterna reads the five by rule with the rules off too (the owner's
  decision): `Model_Alone` asks `aeterna_reading/3` before the model and
  says so in "why?". With the rules on the five are not yet read: a
  statement such as "Jonas hit the sack." still draws no reply.


## A conversation with Aeterna, the engine as its guide (2026-12-28)

Twenty-five turns with Aeterna (Eternity, rules on, Intellectus v6.4);
each of its replies was validated by the engine (`check_lines`). The
engine rejected 3 of 29 sentences, all ordinary English, so all three
were engine bugs. Each was probed against one-slot controls:

- **"I don't know that one."** ("...that answer." passed): "one" after
  this/that/which/each/every/any/another stayed a Number. 0-one-pro in
  `lexicon/mod.rs` makes it the head noun when nothing that could
  continue the phrase follows ("that one person", "one plus one" keep
  their tags). "Which one do you want?" and "I have one." are still
  rejected; they were before.
- **"No — a whale is a mammal."** ("No, a whale..." passed): the
  interjection-lead fallback cut only at a comma; a dash now does the
  same. `comma_mask` also counted a bare dash as a token, so for any
  sentence with one the mask was one too long and never installed; it
  now follows `split_words` and marks the token before a dash.
- **"You haven't told me what your sister is called."** ("I know what
  ..." passed, on `trailing_adjunct`): the embedded-question fallback
  takes where/when/why/how/whether/if with a complete clause, not a
  wh-word that leaves a gap. `embedded_wh_gap` (accept-only) fills the
  gap with "something", at the end or, only when a verb follows the
  wh-word, as the subject. The first version accepted "She knows what
  the cats eats." because `trailing_adjunct` accepts "Something the
  cats eats."; the verb condition closed it. Four rejects pin it in
  `negative_corpus.rs`. "Tell me what ..." is still rejected: "Tell me"
  is not a clause alone.

`make test` passes; the corpus number did not move (182 valid, 73
rejected).

## The engine as Intellectus's judge; a person is not "it" (2026-12-28)

**The judge.** Every sentence of v6.4's held-out readings, 4,449 of them, was
run through `check_lines`:

| Readings | Count | Exactly right |
|---|---|---|
| Accepted | 2,482 | 78.3% |
| Rejected | 850 | 43.5% |

Where the engine rejected the reading but accepted the expected answer
(163 rows), not one reading was right. The engine still refuses about a
quarter of the correct answers, almost all of them in PAWS, comparatives,
SNLI and Winogrande; those are engine work items. As a gate, it is usable
only in the 20 families where it accepts at least 95% of the right answers.
There it would stop 53 wrong readings and lose 11 right ones.

**A person is not "it".** Aeterna said "A doctor is ... Being a human, it
is intelligent and bipedal." The wording came from Lexi:
`answer::dictionary` said "Like all humans, it is ..." of every person
word. It now names the subject again ("Like all humans, a doctor is ...").
`a_person_is_not_it` pins it. Eternity's definitions table was regenerated
for the 46 person entries only.

**A leak to trace.** The regenerated table also held 15 definitions the
engine used to refuse, among them "Blink is shut and open the eyes
quickly." and "Drop is let or make something fall.": verb glosses said as
nouns. Something since the last export accepts them. They were NOT brought
into Eternity; find the route with a negative probe.

## Intellectus v6.6: combining facts, shipped below the rule (2026-12-29)

- A new family, `knowledge/combining`: an entry of several facts (a
  dictionary word's definition split into "A X is G." / "It is a kind of
  K." / "Every c is p.", a zoo animal's class, order, family, continents,
  habitats and diet), shuffled, and one reading that says all of them and
  nothing else. `says_all_and_only` refuses a row whose reading drops a
  fact or adds a word (110 of 982 refused; 724 train, 88 held out,
  `crates/lexi_test/data/intellectus/v6_6/heldout_combining.tsv`).
- v6.5 (from the 8-bit file) was stopped at step 1,900: questions fell
  76% to 49%. The 8-bit start was not the cause: v6.4 itself scores
  68.6/74.7 at 16 bits and 69.3/75.3 at 8, so rounding costs nothing and
  the same weights swing single families 4 to 9 points.
- v6.6 trained in 16 bits from v6.4's f16 weights (3,000 steps, LR 1e-5,
  the five rule families dropped, six families focused at share 0.115);
  `train_intellectus` writes `intellectus16_step*.bin` beside the 8-bit
  exports. Best: step 2,500, 68.9/74.9 at both precisions; outside the
  five, 71.9% (v6.4 72.4% by the same filter); combining 18.2% exact
  (v6.4 0%); questions 52% (v6.4 76%). Ada parity 211 of 211.
- It fails the shipping rule and ships by the owner's decision, for
  combining. With the rules off v6.6 repeated itself on "Who wrote the
  letter?", which v6.4 read. Eternity's retellings (`Own_Words`) already
  give Intellectus entries of several facts ("A penguin is a flightless
  seabird ... It is a kind of bird. Like all birds, it is warm-blooded
  and feathered." retold as one sentence, checked); a 19-turn
  conversation said the same on both models, and on the koala the check
  refused both wordings ("..., and so is this one."). An early claim that
  Eternity never gives several facts at once was wrong: `:why` shows the
  entry. (The explanation is `:why`; a bare "why?" is not a command.)
- Found in the same conversations, the rules' and not the model's:
  "What is my sister's cat called?" is not answered after "My sister has
  a cat named Pepper."; "What do ducks eat?" and "How many legs does a
  duck have?" are beyond it; "It was cold, but the ducks were out.", "I'm
  thinking about getting a dog." and "Goodnight, Aeterna." get no reply.

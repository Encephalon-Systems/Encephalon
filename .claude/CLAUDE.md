# Lexicon Grammaticae — working notes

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

Battery currently 8/9. The miss is "what does a lion eat": the thesaurus has no
edge from `eat` to `diet`, so `diet_type`/`diet_item` are unreachable. That is a
KNOWLEDGE-GRAPH gap, not a bridge bug — and matching on the definition text
("the food and drink habitually consumed") was rejected as the fix, because a
definition-text matcher fires on common words and buys back exactly the wrong
facts the substring band was removed for.

Gotcha: `KnowledgeBase` is `!Send`/`!Sync` (Scryer's `Machine` holds thread-
unsafe state) — one owning thread or a channel, never `Arc<Mutex<_>>`. And
`from_directory` moves the PROCESS working directory, so no other thread may do
relative-path I/O while it loads.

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

Battery 13/14. The miss is "How much does a heart weigh?", and its paired
control is what makes the diagnosis honest: "What is the weight of a heart?"
answers `mass_g = 300`, because `weight` has `mass` in its synonym set and
`weigh` does not. Same knowledge-graph gap as `eat`→`diet`, not a bridge bug.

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
about the resolver — it is evidence about the input. See the next section.

### Found by talking to it (open)

Real lexi_test sessions surface engine false rejects that no synthetic battery
produced. Both of the shapes recorded here are now FIXED: multi-sentence input
by the turn splitter above, and `Do you know what my name is?` by the
embedded-wh wave below. Add the next one here when a session finds it — this
list has been the most productive source of real bugs in the project.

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

Residual, deliberately NOT patched with patterns: `Nobody knows what happens.`
still rejects while `Nobody knows what happened.` passes, because `what` retags
to PronounSubj before a present-tense embedded verb and stays QuestionWord
before a past one. Same construction, different tag by tense — that is a
RESOLUTION bug, and per the note under prose_scan, authoring patterns for both
tags would paper over it. The pairing is printed at the end of
`probe_embedded_wh.rs`.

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
(Was 2769/798 out of 3567/3984, from the READER fix for bold label lead-ins —
997 glued label+definition pairs split, of which 543 had been ACCEPTED as
clauses. Do not quote the +133 as the win; see "A bold LABEL lead-in is two
texts" above for why the valid count rose and what it does and does not mean.)
(Was 2767/800, **+2** from resolver rule 0-premod — and unlike most entries in
this list the +2 is NOT a win: both sentences are heading splices that now parse
as noun-phrase subjects. The rule earns its keep on its probe, 14 real tagging
bugs; this corpus contains no clean instance of the shape. See "Watch the
heading splices" above.)
(Was 2769/798, **-2** from resolver rule 0-modfr — and the -2 is a PRECISION
GAIN, not a regression. Attributed sentence-by-sentence with
`examples/probe_modfr_impact.rs`: the two lost are subjectless bullet fragments
that had been validating through a wrong verb reading, and one heading splice
was gained. See "FIXED: a clause-initial modifier read as the predicate" above.
This is the case the NB below exists for — a falling valid count is not
automatically a loss.)
(Was 3244/3994 all-known and 2557/687. The jump is the DASH fix: `split_words`
stripped `;` but left `—`/`–`/`-` as their own Unknown token, so every sentence
containing a dash was excluded from the all-known pool entirely. That is 323
more sentences measured, of which 212 validate. The reject count rising is the
denominator growing, not a regression.)
(Was 2508/736, **+49** from the NP FACTORING migration — and coverage rising is
the expected result, not a surprise: a composed frame generalises to noun-phrase
realizations the enumeration never got round to writing out.)
(Was 2491/753, **+17** from the two NAME-CONTEXT fixes — the title-case
participle guard and agreement arbitrating name-vs-plural-noun. Both replace a
capitalisation reading with a syntactic one; see "Names vs words" above.)
(Was 3245/3995 and 2492. The candidate count is computed BEFORE any matching,
so a change there can only be segmentation: the merged abbreviation list joined
two sentences into one that still validates. Rejects flat at 753 — pattern
DEDUPLICATION, which removed 19% of the set, changed no verdict at all, which
is what "provably unreachable" should look like from the outside.)
(Was 2454/791, **+38** from the August RESOLUTION pass — the largest move in the
project's history, larger than the original +30 tagger wave. +31 of it landed
before a single new pattern was written. Fifteen mis-tagged words, listed under
"The August log wave" below; the remaining +7 came from the shapes those fixes
UNCOVERED, which could not be authored while the tags were wrong.)
(Was 2447/798, +7 from the August log wave. Almost none of that is the 391 new
patterns: the movers are the two AGREEMENT fixes shipped beside them — an
unreadable numeral is no longer reported as a disagreement, and bare quantifier
subjects are no longer all third-singular. Both were silent hard rejects with
no issue attached, which is why no amount of pattern authoring had found them.
The rule holds: when the corpus number is the goal, fix resolution.)
(Was 2446/799, +1 from the embedded-wh wave — 144 patterns for one corpus
sentence, which is the expected ratio: the wave was aimed at questions a chat
produces, and this corpus is proper-noun-heavy narrative prose. Judge a wave by
the probe it was written against, not by this number.)
(Was 2444/801, +2 from fronted subordination — see the comma note below.)
(Was 2442/803, +2 from the age-noun verb promotion above.)
NB `gaps` prints its reject list as a SAMPLE, so diffing two runs' printed lines
reports sentences that did not actually change verdict. Attribute a suspected
regression by stashing the change and re-validating the sentence directly.
(Was 2440/805, +2 from closing the reject log — see probe_logs.rs.)
(Was 2438/807, +2 from the leading-vocative work — see the comma_mask note below.)
(Was 2436/809, moved +2 by the property-probe bug hunt: the token-based
`is_negative` (which also gave the negative route the declarative fallback tiers
it was dead-ending past), `unwrap_wrapped` for quoted dialogue, and resolver rule
2c for declarative do-support. See examples/probe_invariance.rs and
examples/probe_do_support_homograph.rs.)
(Was 2435/810. `check_article_errors` was the ONLY reject check reading the raw
sentence — `sentence.split_whitespace()` — instead of the tokenized words, so
punctuation stayed glued to the token: `an "hour"` tested `"hour"`, whose leading
quote is not a vowel, and rejected it. Same tags as `an hour`, opposite verdict.
Now takes `&[String]`. Found by examples/probe_bughunt.rs, a PROPERTY probe:
perturb a sentence with punctuation split_words strips, and any verdict change is
a bug by construction. Worth reusing — it took 19 mismatches to 1.)
(Was 2433/812. The a/an fix moved it +2: the three copies of
`starts_with_vowel_sound` each kept their u-/eu-/one- exception lists BELOW an
early return on the vowel LETTER, so the lists never ran and the engine demanded
"an university". `check_article_errors` feeds grammar_issues, which forces a
reject, so every "a unit"/"a Union"/"a unified"/"a one-day" in the corpus was a
false reject. Consolidated into one `utils::starts_with_vowel_sound`; see
examples/probe_vowel_sound.rs. Nothing went the other way — the corpus's only
"an" + u-word is "an unidentified", which is un-+i- and still validates.)
(Was 2430/815, moved by the knowledge-base session — no tagger, pattern or
lexicon code was touched. The likely mechanism, NOT isolated to the three
sentences: `wn_is_a("man", "animal")` is now true where it was false, so the
selectional checks can resolve animacy for man/woman/child from the taxonomy
instead of drawing no opinion. Worth confirming before relying on it.)
Pattern COUNT does not move this: the 16th wave added 20,411 patterns
(31,119 -> 51,530) and the corpus figures did not change by a single sentence.
Systematic waves cover synthetic clause shapes; the residual corpus rejects are
long, messy, proper-noun-heavy prose. Treat a rising pattern count as coverage
of grammar SPACE, not of this corpus.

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
  job now.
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
about the resolver — it is evidence about the input. See the next section.

### Found by talking to it (open)

Real lexi_test sessions surface engine false rejects that no synthetic battery
produced. Both of the shapes recorded here are now FIXED: multi-sentence input
by the turn splitter above, and `Do you know what my name is?` by the
embedded-wh wave below. Add the next one here when a session finds it — this
list has been the most productive source of real bugs in the project.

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

Residual, deliberately NOT patched with patterns: `Nobody knows what happens.`
still rejects while `Nobody knows what happened.` passes, because `what` retags
to PronounSubj before a present-tense embedded verb and stays QuestionWord
before a past one. Same construction, different tag by tense — that is a
RESOLUTION bug, and per the note under prose_scan, authoring patterns for both
tags would paper over it. The pairing is printed at the end of
`probe_embedded_wh.rs`.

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

Current: 3244/3994 sentences all-known (81%); of those 2557 valid, 687 rejected.
(Was 2508/736, **+49** from the NP FACTORING migration — and coverage rising is
the expected result, not a surprise: a composed frame generalises to noun-phrase
realizations the enumeration never got round to writing out.)
(Was 2491/753, **+17** from the two NAME-CONTEXT fixes — the title-case
participle guard and agreement arbitrating name-vs-plural-noun. Both replace a
capitalisation reading with a syntactic one; see "Names vs words" above.)
(Was 3245/3995 and 2492. The candidate count is computed BEFORE any matching,
so a change there can only be segmentation: the merged abbreviation list joined
two sentences into one that still validates. Rejects flat at 753 — pattern
DEDUPLICATION, which removed 19% of the set, changed no verdict at all, which
is what "provably unreachable" should look like from the outside.)
(Was 2454/791, **+38** from the August RESOLUTION pass — the largest move in the
project's history, larger than the original +30 tagger wave. +31 of it landed
before a single new pattern was written. Fifteen mis-tagged words, listed under
"The August log wave" below; the remaining +7 came from the shapes those fixes
UNCOVERED, which could not be authored while the tags were wrong.)
(Was 2447/798, +7 from the August log wave. Almost none of that is the 391 new
patterns: the movers are the two AGREEMENT fixes shipped beside them — an
unreadable numeral is no longer reported as a disagreement, and bare quantifier
subjects are no longer all third-singular. Both were silent hard rejects with
no issue attached, which is why no amount of pattern authoring had found them.
The rule holds: when the corpus number is the goal, fix resolution.)
(Was 2446/799, +1 from the embedded-wh wave — 144 patterns for one corpus
sentence, which is the expected ratio: the wave was aimed at questions a chat
produces, and this corpus is proper-noun-heavy narrative prose. Judge a wave by
the probe it was written against, not by this number.)
(Was 2444/801, +2 from fronted subordination — see the comma note below.)
(Was 2442/803, +2 from the age-noun verb promotion above.)
NB `gaps` prints its reject list as a SAMPLE, so diffing two runs' printed lines
reports sentences that did not actually change verdict. Attribute a suspected
regression by stashing the change and re-validating the sentence directly.
(Was 2440/805, +2 from closing the reject log — see probe_logs.rs.)
(Was 2438/807, +2 from the leading-vocative work — see the comma_mask note below.)
(Was 2436/809, moved +2 by the property-probe bug hunt: the token-based
`is_negative` (which also gave the negative route the declarative fallback tiers
it was dead-ending past), `unwrap_wrapped` for quoted dialogue, and resolver rule
2c for declarative do-support. See examples/probe_invariance.rs and
examples/probe_do_support_homograph.rs.)
(Was 2435/810. `check_article_errors` was the ONLY reject check reading the raw
sentence — `sentence.split_whitespace()` — instead of the tokenized words, so
punctuation stayed glued to the token: `an "hour"` tested `"hour"`, whose leading
quote is not a vowel, and rejected it. Same tags as `an hour`, opposite verdict.
Now takes `&[String]`. Found by examples/probe_bughunt.rs, a PROPERTY probe:
perturb a sentence with punctuation split_words strips, and any verdict change is
a bug by construction. Worth reusing — it took 19 mismatches to 1.)
(Was 2433/812. The a/an fix moved it +2: the three copies of
`starts_with_vowel_sound` each kept their u-/eu-/one- exception lists BELOW an
early return on the vowel LETTER, so the lists never ran and the engine demanded
"an university". `check_article_errors` feeds grammar_issues, which forces a
reject, so every "a unit"/"a Union"/"a unified"/"a one-day" in the corpus was a
false reject. Consolidated into one `utils::starts_with_vowel_sound`; see
examples/probe_vowel_sound.rs. Nothing went the other way — the corpus's only
"an" + u-word is "an unidentified", which is un-+i- and still validates.)
(Was 2430/815, moved by the knowledge-base session — no tagger, pattern or
lexicon code was touched. The likely mechanism, NOT isolated to the three
sentences: `wn_is_a("man", "animal")` is now true where it was false, so the
selectional checks can resolve animacy for man/woman/child from the taxonomy
instead of drawing no opinion. Worth confirming before relying on it.)
Pattern COUNT does not move this: the 16th wave added 20,411 patterns
(31,119 -> 51,530) and the corpus figures did not change by a single sentence.
Systematic waves cover synthetic clause shapes; the residual corpus rejects are
long, messy, proper-noun-heavy prose. Treat a rising pattern count as coverage
of grammar SPACE, not of this corpus.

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

### The size is ENUMERATION, not grammar — and factoring is blocked

`examples/probe_np_compression.rs` replaces every maximal noun-phrase run in a
pattern with one constituent and counts what is left: **104,165 patterns are
14,812 distinct constructions — a 7x factor**, and `cf7` alone collapses 6x.
The engine is not describing 104k things. It is describing ~15k things, once per
realization of the noun phrases in them.

That is the honest answer to "make it smaller": FACTOR the cross products with
`Slot::sub(Category::NounPhrase)`, which loses no construction, rather than
DELETE waves, which loses seven corpus sentences per 25%.

### UNBLOCKED: composed patterns are agreement-checked

`examples/probe_np_feasibility.rs` measured the blocker and now measures the
fix:

    1. does a composed pattern match?      3/3   yes
    2. does AGREEMENT survive it?          3/3   yes   (was 0/3)

The bug was one `continue`. A pattern with sub slots was matched by `reach_ends`
— pure shape, "do the words fit" — and then SKIPPED `match_slots_resolved`, the
agreement-aware walk, entirely. So "The dog see the man." validated through a
composed noun phrase.

The fix is `Lexicon::flattenings`, which replaces `reach_ends`: it returns every
way the slots can consume the words PAIRED WITH the flat slot sequence that
analysis used, sub slots replaced by the concrete sub-pattern slots chosen for
them. The matcher then runs the ordinary walk over each flattening and accepts
the pattern if ANY is licensed — which is what a parser does, try analyses until
one survives the constraints. Deliberately NOT a second agreement
implementation inside the composed path: one walk, one place, or the two drift.

Three things to know:

- **Capped at `MAX_FLATTENINGS` (12).** An ambiguous grammar produces
  exponentially many parses; a matcher that stalls is worse than one that
  misses a rare reading. The NP grammar produces a handful per slot.
- **Matching cost is unchanged** (206.5 -> 209.1 us/sentence): nothing in the
  shipped grammar uses composition yet, so the new path is not on the hot loop.
- **`tests/composition.rs` had pinned the bug.** It asserted the full 3x3 NP
  cross product matched, including "dogs sees the dog" — an agreement error the
  old composed path could not see. Its subject list is now singular-only for a
  VerbSg frame, and `frame_enforces_agreement_through_a_composed_subject` pins
  the fix from the other side.

**The 7x factoring is now available to do.** Migrating a wave means replacing
its enumerated NP runs with `Slot::sub(Category::NounPhrase)` and registering
the NP shapes once; the precision ratchet now speaks for the result.
By contrast the TAGGER fixes moved it +30 (2400 -> 2430): the 0-prep retag
(beside/behind/inside/... resolved Adverb before a noun phrase) gave +27, and
0-prep-v (near took a VerbBase primary because verbs load first) gave +3. When
the corpus number is the goal, fix resolution, not pattern count.
(The old 2390/855 figure here was stale: re-measuring on a pristine tree showed
2396/849 before any of this session's changes.)
Bulk vocabulary went 10k → 100k words across this session; all-known moved by
only +21 sentences total, confirming the note below — the residual gap is not
English words, so do NOT expect vocabulary work to move this number.
The remaining vocabulary gap is mostly **German quotation vocabulary** and `v.`/
`vs` legal citations — not English words, so English vocab work won't move it.

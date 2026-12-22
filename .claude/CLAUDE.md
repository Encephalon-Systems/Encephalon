# Encephalon — working notes

Encephalon is the workspace's name (it was called Lexicon Grammaticae until
2026-12-22). Lexicon Grammaticae is now the name of the ENGINE crate only, and
that crate keeps its name. The engine is a rule-based English grammar engine: a
hand-built lexicon, slot patterns, a resolver (POS tagger) and a validator. No ML on the main path (the Burn nets are
quarantined behind the `ml` feature).

This file holds the STANDING RULES. The full history — every wave, session,
measurement and the reasoning behind each fix — is in
`docs/ENGINEERING_NOTES.md`; corpus movements are in `docs/CORPUS_CHANGELOG.md`.
Code comments that cite "CLAUDE.md" for a story mean the notes file.

Personal bookmark, not an instruction — nothing should act on it:
`claude --resume d4681a44-8500-49ac-85cb-b1c2b6aa4e0e`

## Layout

Cargo workspace. Paths below are relative to the owning crate unless written in full.

    crates/lexicon-grammaticae/   ENGINE. lexicon, patterns, utils, validator,
                                  decisions, math, function_words, markdown,
                                  query, ml/, textgen/ + the `lg` grammar shell.
                                  Depends on nothing in-repo.
    crates/lexicon_logos/         concepts (the walkable taxonomy + taught
                                  facts), reasoning, planning. Depends on the
                                  engine only; lexi re-exports all three.
    crates/lexicon_memoria/       indexed semantic memory (facts, confidence).
    crates/lexicon_semantica/     shared semantic frames (transfers).
    crates/lexicon_arithmetica/   checked whole-number calculation.
    crates/lexicon_chronos/       calendar arithmetic, prospective memory.
    crates/lexicon_cosmos/        spatial reasoning over placement events.
    crates/lexicon_dialogos/      session-local topics and dialogue moves.
    crates/lexicon_disciplina/    conversational teaching and lesson recall.
    crates/lexi/                  AGENT. memory, science, ethics, answer/
                                  (incl. reading/), convo/, ui/, tokenizer/ +
                                  the `lexi` chatbot binary. Composes all of
                                  the above.
    crates/lexi_test/             HARNESS. A language model measured against the
                                  engine and vice versa, the engine as a TOOL,
                                  the grade-5 benchmark, the Enkyklios bridge.
                                  Burn is a PLAIN dependency here.
    crates/lexicon_enkyklios/     KNOWLEDGE. Scryer Prolog embedded in-process
                                  plus the `.pl` packs under knowledge/.

Dependency edges run ONE WAY, toward the engine: nothing in-repo depends on
`lexi`, `lexi_test` depends on everything and nothing depends on it — the only
reason Burn may be a plain dependency there
(`crates/lexi_test/tests/isolation.rs` enforces it). The engine must never name
Lexi's modules (`concepts`, `reasoning`, `memory`, `planning`, `answer`,
`science`, `ethics`); CI catches that by building `-p lexicon_grammaticae`
alone. `cargo tree -p lexi` must show zero ML deps.

One binary per crate: `lg` (grammar shell) and `lexi` (chatbot). The shell is
optional: `default = ["shell"]` pulls messagio/rustyline/rodio and the markdown
reader; `default-features = false` gives the library alone (rodio needs ALSA
headers). CI builds `-p lexicon_grammaticae --lib --no-default-features`.

## Commands

```sh
make help                     # every entry point, with the reasoning
make test                     # = cargo test --release --workspace  (the gate)
make test-fast                # everything except the ~6min pattern ratchet
make warnings                 # reproduce CI's -D warnings across feature sets
make corpus                   # prose_scan gaps over corpus/ (original prose)
make probes                   # list the diagnostic probes
make grade5                   # grade-5 + bAbI benchmark (PER_TASK=1000 for full)
make babi                     # fetch bAbI (pinned commit, SHA-256 checked)

# ALWAYS --release; the aliases in .cargo/config.toml bake it in.
cargo t                       # test --release --workspace
cargo tlg / cargo tlexi       # one crate only
cargo lg / cargo lexi         # the two binaries
make engine-only              # engine as a pure library (no shell, no ALSA)
cargo probe probe_invariance  # run a probe
echo "The house that Jack built collapsed." | cargo probe tags

make ml                       # quarantined trainers, CPU (NdArray)
LEXI_BATCH=2048 make ml-gpu   # Vulkan; nets are dispatch-bound, batch is the lever
```

A worktree must use its own `CARGO_TARGET_DIR`, or it overwrites the main tree's
example binaries and cargo runs stale code.

## Build hygiene

ZERO warnings across every feature combination (default,
`--no-default-features`, `markdown`, `ml`). CI uses `RUSTFLAGS=-D warnings`, the
pre-commit hook checks it. Add a warning, fix it in the same commit.

The quarantined ML modules carry a scoped `#![allow(dead_code)]` on purpose:
each consumer `#[path]`-includes the whole module and uses half its API (the
`lexi` binary inference, `examples/convo.rs` training). Do not delete the
"dead" half.

`#[path]` includes expand `crate::` and `CARGO_MANIFEST_DIR` to the CONSUMING
crate. `ml::MODEL_PATH` is wrong for a foreign consumer (lexi_test builds the
engine path itself), and `markdown/mod.rs` keeps its own abbreviation list for
the same reason — `markdown::tests::agrees_with_utils` keeps it in step with
`utils::is_abbreviation`.

## The ratchets

- `crates/lexicon-grammaticae/tests/generated_corpus.rs::every_pattern_has_a_validating_instance`
  is a **ratchet at zero**: every pattern is instantiated and validated, and
  any failure is a regression — a pattern that broke, or one authored against
  tags the resolver does not produce. Fix the pattern, the engine or the
  generator; raise `FAILURE_BUDGET` only as a last resort, with justification.
  It catches only false REJECTS, and removing patterns can never fail it.
- `tests/negative_corpus.rs` is the over-acceptance side. When you loosen the
  engine, add a negative test yourself.
- `tests/new_patterns.rs` coverage reports — re-check after any lexicon scrub
  or tagging change; patterns are sometimes authored against buggy tagging.
  `no_two_patterns_share_a_shape` guards deduplication.
- `tests/thesaurus_coverage.rs`: every lexicon noun/adjective/adverb needs a
  thesaurus entry. `no_duplicate_thesaurus_keys`: a duplicate key does not
  shadow, it adds a second sense.

## How to work here

- **Probe first.** Write a throwaway `examples/probe_*.rs` in the relevant
  crate, measure the real failure, then fix. Pair every case with a CONTROL that
  differs in one slot (`Jack` vs a novel name; with vs without a determiner).
  A recurring failure is equally consistent with a missing pattern and a
  mis-tagged word; the control tells them apart. Choose frames that cannot
  confound the measurement (a homograph in the frame manufactures a second error).
- **Property probes beat hand-picked batteries.** Apply a transformation that
  cannot change the tags and report every pair whose verdicts differ — each is a
  bug by construction (`probe_bughunt.rs`, `probe_invariance.rs`,
  `probe_invariance_wide.rs`).
- **When two sentences share tags but not verdicts, print what MATCHED**, not
  just the tags. A pass can be riding a fallback (`trailing_adjunct`) rather
  than an analysis.
- **Anything that resolves text must mirror `Validator::validate` exactly**:
  downcase → `split_words` → `expand_contractions` → install the caps and comma
  masks (`CapsHintGuard::install_for`, built from the ORIGINAL text). Never
  hand-roll it — call `lexicon_grammaticae::resolve_like_validator`.
- **Read `words`, not `sentence`.** A check on the raw string misses
  sentence-final words and is fooled by wrapping quotes.
- **Tagger tests assert TAGS, not `is_valid`.** Most sentences validate under
  either tagging. Verify every new test FAILS with the change stubbed out.
- **A wave needs its own negative probe, run twice** — with and without the
  wave — to tell a new leak from an old one.
- **A consultation is a probe.** When Lexi, Sermo or the benchmarks get
  ordinary English refused by the engine, that is an engine bug report. Real
  conversations with the `lexi` binary have been the most productive source of
  bugs; record what a session finds in the notes file, and pin each fix in
  `crates/lexi/tests/turns.rs` / `validator_constraints.rs`.
- **Triage a reject log before authoring** (`probe_log_triage.rs`): UNKNOWN /
  ISSUE / FRAGMENT / NOMATCH, NOMATCH grouped by tag sequence. Do not author
  patterns over a mis-tagged word; a later tagger fix breaks them.
- **When a correct-looking rule keeps producing one wrong shape, suspect the
  input path** (segmentation, the markdown reader), not the rule.

## Engine rules

### Resolver
- Verbs load before nouns, so a noun∩verb homograph gets a VERB primary. Much
  of the resolver exists to demote it; expect that shape.
- **Two errors blocking each other** is common (each word waits for the other
  to be retagged first: `behind bars`, `Louise Little`). Retag the PAIR together.
- The capital is silent at position 0 and in title case. Prefer SYNTACTIC
  evidence (agreement, a later finite verb, a preceding auxiliary) to
  capitalisation. A rule that promotes a name must also ask the agreement
  question (a proper noun is 3rd-singular) — in the caps pass as well as 0-pn.
- A word right after a determiner is not the main verb; the determiner twin of
  a sentence ("The brave men…") shows the intended tag for the bare one.
- Rules that retag on a word list should gate on the WORD where the tag lies
  (participle-only forms, literal operators).

### Patterns and the validator
- **A slot names a TAG, so an operator slot is any finite verb.** Frames that
  need a literal word (do/does/did, has/have/had, a modal, "to") carry a
  `licensed` check by prefix (`neg_st_`, `perf_st_`, `social_questions::licensed`),
  run by every matcher including `match_by_purpose`. When you add one, the
  generator must learn to write the literal too, or the ratchet fails.
- Slot patterns cannot express agreement; the agreement checks do. Many are
  gated behind `!is_question`, so question shapes need their own check
  (`check_inverted_copula_agreement`, `check_wh_copula_agreement`, …).
- **Do not cross what cannot agree.** A subject table pairs each shape with
  the verb forms it licenses; a full cross product authors errors.
- **Every fallback that re-judges a peeled/stripped span is ACCEPT-only**, and a
  new accept-only fallback probes every sentence that was "rejected because
  nothing matched" — run the negative ratchet before trusting it. A diagnosis
  added after the verdict (`explain_subject_agreement`) must never create a
  reject.
- **`CLAUSE_BUDGET`** caps distinct analyses per `validate`. Every route it cuts
  must stay accept-only, and exhaustion is reported (`budget_exhausted`) and
  never memoized. Fix over-long input by splitting, not by raising the budget.
- `validate` re-enters itself; `CapsHintGuard` and `NAME_STANDINS` RESTORE on
  drop. Drop guards in reverse order of creation.
- Noun phrases are stated once in `patterns/noun_phrase.rs` and composed with
  `Slot::sub(Category::NounPhrase)`; `Lexicon::flattenings` lets the agreement
  walk see inside them (one walk, not a second copy). Do not factor predicate
  shapes — those are the constructions themselves.
- `dedup_patterns` runs at the end of `init_patterns`. Anything that edits
  `patterns` afterwards must call it again and `invalidate_pattern_index`.
- Deleting "unused" pattern waves was measured and rejected: they are
  0.01% load-bearing and nothing marks which part.

### Lexicon
- `src/lexicon/types.rs` is a dead stub; the real `WordType` is in `src/lexicon/mod.rs`.
- `verbs/sublexicon.rs` holds polluted non-verbs. Nouns auto-register from
  thesaurus headwords; adjectives do not, so a scrubbed adjective goes Unknown.
  Scrubbing a stem can orphan derived forms. Candidate lists over-flag ~2× —
  check each word in its corpus sentence first.
- The thesaurus scanner reads quoted tokens even inside comments: keep example
  words unquoted in comments. Never list a hypernym in a `syn()` entry (tables
  are symmetrised at load). A verb → noun answer edge goes in
  `thesaurus::noun_forms`, not the synonym lists.
- Bulk-import residue: given names and adverbs filed as common nouns
  (`afterwards` as a plural). Census names get an ADDED ProperNoun reading,
  never a primary one; `HOMOGRAPH_NAMES` excludes ordinary words.
- `verbs::is_invalid_ed_past` rejects invented pasts only for irregular stems
  not in `DUAL_PAST`; homograph verbs (lie, wind, ring) have two pasts.
- Anything reading the old no-plural list must go through
  `takes_no_regular_plural`; `INVARIANT_NOUNS` is the subset that may be plural.

### Segmentation
- `split_words` drops bare dashes and splits glued em/en dashes; a hyphen never splits.
- `utils::split_sentences` guards abbreviations, initials and acronyms; a
  sentence ending in an acronym is deliberately not split.
- The markdown reader emits a `**Label:**` lead-in as its own block; the colon
  is the signal.

## Reading the corpus number (prose_scan)

`-- <path> [mode] [maxval]` — maxval is the THIRD arg. Modes: `gaps` (default),
`nouncheck` / `adjcheck` (run these first in a vocabulary session), `audit`,
`metric`, `mfail`, `buckets`. `gaps` validates the first `maxval` all-known
sentences, so pass a maxval above the corpus size when comparing.

The corpus is `corpus/` — ORIGINAL prose written for this repo (rules in
`corpus/README.txt`: nothing copied, never edit a sentence to make it pass,
add rather than replace). The old `history_files` corpus was DELETED for
copyright risk: never restore, re-fetch or suggest it. Its figures in the
changelog (last: 2902/723) are history and are not comparable.

Current: 256/259 sentences all-known (**99%**); of those 181 valid, 75
rejected. When this moves, add an entry to `docs/CORPUS_CHANGELOG.md` and update
this line. When the corpus itself grows, the pool changes too: record the new
baseline separately from any engine change.

- A falling valid count is not automatically a loss, nor a rising one a win;
  the reject checks and negative ratchet speak to over-acceptance.
- Resolution fixes move it; pattern count and English vocabulary barely do.
- A change in pool size can only be segmentation or tokenization.
- `gaps` prints a SAMPLE of rejects; attribute a regression by re-validating
  the sentence directly, not by diffing output.

## Lexi (crates/lexi)

### Knowledge and reasoning
- The taxonomy (engine `src/lexicon/semantics/wordnet.rs`) is the knowledge
  base; `concepts` walks it and folds in taught facts; `reasoning` always
  carries the derivation.
- **Verdicts are three-valued and No must be EARNED** — declared exclusivity
  (`exclusive_groups` / `partition_parents`), asymmetry, or an antonym edge.
  Siblings are not exclusive by default (person's children are roles). The rule
  lives once, in `WordNet::exclusive_witness`.
- **Properties are stated of CATEGORIES, as adjectives**, and only what holds of
  every member.
- `WordNet::similarity` is Wu-Palmer with the shared ancestor; `depth` is the
  LONGEST chain up. `None` = unknown word; `Some((0.0, None))` = no common
  ancestor. A tie usually means the taxonomy is flat there. Parents are listed
  most-specific-first.
- Negative facts are `Relation::DistinctFrom`; their parse forms must stay ahead
  of `" is "` in `recall.rs::parse_fact`.

### The sense checker
- `violations` claim WRONG, `notes` claim ODD. Notes floor at `SOFT_FLOOR`
  (0.55) against a 0.5 threshold, so a note can never create a rejection.
- Abstractness needs POSITIVE evidence (`coherence::is_abstract`); unclassified
  is not abstract.
- Do not grade objects that PASS the hard check (Wu-Palmer is depth-sensitive
  and doubts canonical objects).
- Notes are spoken as an aside (`answer::sense_misgiving`), never through
  `sense_objection`, which replaces the reply. Questions are exempt.

### Readers (answer/reading/)
Shared principles across the world, prose, logic, quantity and clue readers:
- **Answer only what was asked**; the supporting sentence, working and clue go
  in the evidence ("why?"), because the passage's own words are the wrong
  answers a scorer fails as a hedge.
- **Inferred is said as "probably"; an assumption is said.** No is earned
  (a contrary sign, a counterexample), never read from absence. An unstated
  count is not zero; an ambiguous one is withheld.
- An unread sentence is skipped, not fatal; first-person narration and chat
  must not be claimed as a passage (both directions pinned).
- A question's clause is tagged as a fragment, so try every split rather than
  trusting its tags.
- Commonsense tables (`needs.rs`, `signs.rs`, verb tables) are small and
  explicit; what serves a need comes from the taxonomy.
- Order matters: specialised reader → world model (story time) → logic.
- Do not tune to win a dataset disagreement (bAbI 5 and 16 misses are kept).
- Trace with `LEXI_WORLD_TRACE`, `LEXI_PROSE_TRACE`, `LEXI_LOGIC_TRACE`,
  `LEXI_QUANTITY_TRACE` (use `--plain`; the TUI mutes fds 1 and 2).

### Memory
- Save files are Postcard under `crates/lexi/memories/` (gitignored), sniffed by
  MAGIC string, written atomically, capped at `MAX_SAVE_BYTES` by evicting
  low-confidence old facts. `save_markdown` exports; `load` still reads it.
- The checkpoint is positional Postcard: adding a field breaks every save file.
- Introductions ("I'm X") are CONVERSATION state; "My name is X" is memory.
  Questions about the user read both (`Context::about_user`).
- `tests/memory.rs::scratch` keys files by test name — never share a key.

### Sermo (the language model; replaced Lingua 2026-12-20)
- Sermo is the ONLY model in Lexi (`crates/lexi/src/sermo/`, plain Rust, f16
  weights in `experiments/sermo/sermo.bin`, < 100 MB; Burn only in
  lexi_test). Lingua and its code are gone; do not restore them. Procedure,
  data, licences and results: `experiments/sermo/README.md`, `DATA.md`.
- A new checkpoint ships only after `make sermo-eval` holds every held-out
  set (Lingua's and `heldout.tsv`) and `cargo test --release -p lexi` passes.
  `synthetic.py` must never train on a held-out wording (`check()` aborts).
- The hybrid is RULES FIRST for anything the rules WORKED OUT: answers,
  readings, arithmetic, event echoes and every admission of not knowing are
  never replaced. Sermo speaks where the rules were SILENT, and may also
  override a STOCK reply (`social::is_stock`: template reflections, "Noted: …"
  echoes, the farewell, a goal's opening question — the user's decision,
  2026-12-19, to sound less mechanical). An override must keep the kind of
  turn (`keeps_the_move`) and name the user's feeling (`names_the_feeling`).
  Sermo sees the turn and Lexi's previous reply only. It is ATTRIBUTED in
  "why?", which names the stock reply it replaced.
- **Plans first, the engine WRITES them.** Templates are filled from the
  turn's own words as the ENGINE tags them; `plan_fits` keeps only plans
  whose slots, polarity and cue (introduction, liking, past outing, wish,
  lesson, weariness, good news…) fit; Sermo chooses by likelihood WITHIN
  specificity tiers (more slots first, floor `PLAN_FLOOR - SLOT_CREDIT*slots`)
  — raw mean log-prob prefers the generic reply. New reply kinds are a `Plan`
  variant plus its `parts()` and a template, never a string.
- **Free text is the exception and is guarded** (`free_text_fits`): it
  validates sentence by sentence, makes NO claim (each sentence asks or
  reacts), invents no name/number/feeling/life, never claims to perceive the
  user, never challenges ("Why did you…"), and sympathy needs trouble. It
  never answers a question and never replaces a farewell, a goal opener or a
  "Noted:" echo. When a guard hole is found, add the case to the guard's test.
- Trace a turn: `:sermo <prompt>` in the REPL, or
  `SERMO_CASES=<tsv> LEXI_SERMO_TRACE=1 cargo run --release -p lexi --example evaluate_sermo`.

### TUI and tokenizer
- Palettes are per background (`LEXI_THEME`, `COLORFGBG`); change a colour in
  BOTH. Look at it: `LEXI_TUI_SHOTS=<dir> cargo test --release -p lexi --bin
  lexi shots`, then `crates/lexi/tools/render_shots.py`.
- The tokenizer is HF tokenizer data in RON (no `tokenizers` crate).
  `distill` keeps tokens by firing count and always keeps every single
  character (and its `▁` form) so anything stays encodable.

## lexi_test (the harness)

- Two arms: model → engine (`agreement.rs`; keep every disagreement) and
  engine → model (`masked.rs`). The backend is the engine's checked-in
  grammaticality net; agreement is partly circular, so differences matter.
- **A TURN is not a SENTENCE.** Measurement is per sentence. A turn is answered
  directly only when every sentence was computed.
- **`tools::consult`**: `Computed` (the CAS derived it) is the answer and
  displaces the model; `LookedUp` is one capped prompt line of grounding.
  Consulted AFTER scoring. A tool that answers wrongly is worse than none: an
  English word is not a variable, and a bare number is not an atomic number.
- **GPT-NeoX loader** (`src/gptneox.rs`): partial rotary, parallel residual,
  LayerNorm with bias, packed QKV in contiguous `[Q;K;V]`. Every mistake is
  silent — check OUTPUT with `probe_gptneox.rs` (6/6 on pythia-410m).
  `complete` is the raw continuation, no chat template.
- `runs/memory.postcard` is shared by every model; `:forget` between models.
- **Grade-5 scoring**: a hedge (naming another answer or a distractor) fails,
  and the no-passage CONTROL marks a pass `blind`. Word-meaning items use words
  the dictionary does not know.

## Enkyklios (crates/lexicon_enkyklios)

- **PULL, not inject**: one narrow query per turn, one capped line to the model.
- **No domain word in Rust.** Packs, entrypoints and predicates are discovered;
  a new pack needs no Rust change. `holds_knowledge_pack` defines a pack once.
- A wrong fact is worse than none: never match a relation on a bare substring,
  match subjects part-wise, report EVERY value of a relation, name the resolved
  subject, and never answer a magnitude question with an arity-1 `true`.
  Synonyms are a fallback after the asked word.
- **Packs share one flat predicate space.** Facts go in imported files, shared
  names are declared `multifile`, everything private is namespaced by pack.
  `unguarded_collisions()` non-empty is a load-time defect.
- Packs contain REPLs. `predicates()` withholds anything reaching a Prolog I/O
  builtin; every query is bounded by `INFERENCE_BUDGET`
  (`call_with_inference_limit`, needs `library(iso_ext)`); exceeding it is an
  error, never a short result; streams are pinned in-memory.
- **Never drop a query iterator mid-flight** — use `once/1` and drain to a Vec,
  or Scryer aborts in a destructor.
- `KnowledgeBase` is `!Send`/`!Sync`. `from_directory` moves the process CWD
  (serialised by `CWD_LOCK`), so no other thread may do relative-path I/O
  during a load.
- The packs are not authoritative; prefer omitting a predicate to guessing it.

## The query language (src/query/)

`words` / `patterns` / `sentences` domains, exposed as
`lexicon_grammaticae::query()` and `lg`'s `:query`. A predicate from the wrong
domain is REFUSED, never silently empty. `sentences` runs over a caller-supplied
slice (`:read` replaces it). Lexi's learned facts are deliberately unreachable.

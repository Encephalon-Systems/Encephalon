# Lexicon Grammaticae — working notes

A rule-based English grammar engine: a hand-built lexicon + ~51k slot patterns +
a resolver (POS tagger) + a validator. No ML on the main path (the Burn nets are
quarantined behind the `ml` feature).

Personal bookmark, not an instruction — nothing should act on it:
`claude --resume d4681a44-8500-49ac-85cb-b1c2b6aa4e0e`

## Commands

```sh
cargo build --release
cargo test --release          # ~75s warm; ALWAYS --release (debug loads 51k patterns per test binary)
cargo run --release --example prose_scan --features markdown -- history_files gaps 4000
echo "The house that Jack built collapsed." | cargo run --release --example tags

# Quarantined ML trainers. `ml` = CPU (NdArray); `ml-vulkan` = GPU (Burn's
# Vulkan backend, SPIR-V via CubeCL). Both keep Burn out of the default build.
cargo run --release --example textgen --features ml            # CPU
LEXI_BATCH=2048 cargo run --release --example textgen --features ml-vulkan
```

The nets are tiny, so on the GPU they are **dispatch-bound, not compute-bound**:
at the default batch 256 Vulkan is only ~1.17x the CPU. The lever is batch size
(`LEXI_BATCH`) — 2048 gives ~4.6x over the CPU baseline at equal validation
accuracy. Raising it is nearly free on the GPU and does NOT help on the CPU.

Baseline is GREEN: all tests pass. ~169 build warnings are pre-existing (mostly
dead code), as is one `unreachable pattern` at validator.rs:342 (a duplicate
`"those"` arm). Don't treat those as your regressions.

## The invariant that matters

`tests/generated_corpus.rs::every_pattern_has_a_validating_instance` is a
**ratchet at zero**: it instantiates every pattern and validates it, and ANY
failure is a regression — either a pattern that used to be satisfiable broke, or
one was authored against tags the resolver does not produce. Fix the pattern or
the engine; raise `FAILURE_BUDGET` only as a last resort, with justification.

It only catches false REJECTS. It cannot see over-acceptance, so when you loosen
the engine, add a negative test yourself.

## How to work here

**Probe first.** Write a throwaway `examples/probe_*.rs`, measure the real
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
`lexicon_grammaticae::resolve_like_validator`, defined in src/validator.rs right
next to `validate` so the two are edited together. Seven examples used to carry
private copies of it; call the shared one instead.

**Tests for tagger changes must assert TAGS, not `is_valid`.** Most sentences
validate under either tagging, so an `is_valid`-only test passes with the feature
disabled and tests nothing. Verify a new test fails when you stub the change out.

**After any lexicon scrub**, check `tests/new_patterns.rs` coverage reports:
patterns are sometimes authored against buggy tagging, and fixing the tag breaks
them.

## Knowledge & reasoning

The taxonomy in `src/lexicon/semantics/wordnet.rs` is the knowledge base;
`src/concepts` makes it walkable and folds in learned facts; `src/reasoning`
draws conclusions and **always carries the derivation**. Three things about it
are easy to get wrong:

- **The relation tables are authored one-way and closed under symmetry at load**
  (`symmetrize`). Before that, `get_synonyms("automobile")` was empty and the
  word had no edges at all — reasoning silently could not reach it. Consequence:
  never list a hypernym in a `syn()` entry (it becomes a backwards claim);
  `tests/reasoning.rs::synonymy_and_antonymy_are_symmetric` pins this.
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

The exclusivity rule itself lives once, in `WordNet::exclusive_witness`,
parameterized over an ancestor source, because two callers need it over
different hierarchies (`ConceptGraph` includes taught facts; `coherence.rs` must
not). Note `src/main.rs` compiles its OWN module tree and does not include
`concepts` — a `crate::concepts` use inside `src/lexicon/**` breaks the `lexi`
binary while the lib still builds.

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

## Lexicon gotchas

- **The thesaurus is hard-enforced.** Every lexicon noun/adjective/adverb needs a
  thesaurus entry or `tests/thesaurus_coverage.rs` fails. The scanner reads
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
- `src/lexicon/types.rs`'s enum is a dead stub; the real `WordType` is in
  `src/lexicon/mod.rs`.

## prose_scan

`-- <path> [mode] [maxval]` — **maxval is the THIRD arg**; passing it second
silently sets `mode` and leaves maxval at 400. Modes: `gaps` (default),
`nouncheck` / `adjcheck` (standing lexicon-drift detectors — run these first in
any vocabulary session), `audit`, `metric`, `mfail`, `buckets`.

`gaps` validates the FIRST `maxval` all-known sentences, so vocabulary work
changes *which* sentences are sampled — pass a maxval above the corpus size when
comparing before/after, and prefer reject counts to percentages.

Current: 3245/3995 sentences all-known (81%); of those 2435 valid, 810 rejected.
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

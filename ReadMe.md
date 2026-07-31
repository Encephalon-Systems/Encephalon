# Lexicon Grammaticae

**A real-time English grammar validation library and interactive shell with dynamic lexicon loading and audio-visual feedback.**

Lexicon Grammaticae is a Rust-based NLP tool that validates English sentences against a comprehensive set of grammatical patterns. It features a dynamic lexicon that detects verb conjugations (`-ing`, `-ed`, `-s`) and noun plurals on the fly, a context-aware word disambiguation engine, a rich pattern-matching system covering 127,000+ grammatical structures, an interactive grammar shell, and a grammar-aware conversational REPL — both with synchronized audio-visual feedback. Three optional, quarantined neural models built on it let Lexi also *judge* grammaticality (a confidence-scoring classifier), *generate* fresh, grammatical sentences, and *understand* a conversation's intent (a dialogue-act classifier). A fourth quarantined, dependency-free module lets it *read* external Markdown corpora — extracting sentences from `.md` files and feeding them to the engine.

<video src="https://codeberg.org/VulpesPhantasma/lexicon_grammaticae/raw/branch/main/lexicon_grammaticae_example.mp4" controls width="100%"></video>

---

## The workspace: two crates, shipped together

The repository is a Cargo workspace holding two **standalone** crates:

| Crate | What it is | Depends on |
| :--- | :--- | :--- |
| [`crates/lexicon-grammaticae`](crates/lexicon-grammaticae) | The grammar **engine**: hand-built lexicon, ~127k slot patterns, the resolver (POS tagger), the validator, and the WordNet-style taxonomy. Ships the **`lg`** grammar-validation shell. Knows nothing about conversation. | nothing in this repo |
| [`crates/lexi`](crates/lexi) | The **agent**: memory, the concept graph, reasoning, planning, the science knowledge base and the answer/response layer. Ships the **`lexi`** chatbot. | the engine |

Two binaries, one per crate — each crate ships its own front-end:

| Binary | Crate | What it is |
| :--- | :--- | :--- |
| `lg` | engine | The grammar validation shell. Type sentences, get verdicts, tags, diagnostics. |
| `lexi` | agent | The conversational REPL. Remembers across sessions, reasons, shows its derivations. |

The engine's shell is optional. `default-features = false` gives the grammar
library alone — no terminal front-end, no audio stack, and in particular no
ALSA system dependency:

```toml
lexicon_grammaticae = { version = "0.3", default-features = false }
```

**The dependency edge runs one way: `lexi → lexicon_grammaticae`, never back.**
That is what keeps the engine usable as an ordinary grammar library, and CI
proves it by building the engine entirely on its own.

```bash
cargo build -p lexicon_grammaticae --lib --no-default-features   # engine alone
cargo test  -p lexi                  # agent tests only
cargo t                              # everything
```

Use the engine from your own project:

```rust
use lexicon_grammaticae::{init_patterns, Lexicon, Validator};

let mut lexicon = Lexicon::new();
lexicon.load_all();
init_patterns(&mut lexicon);

let validator = Validator::new(&lexicon);
assert!(validator.is_valid("The house that Jack built collapsed."));
```

---

## Features

- **127,000+ Grammar Patterns** covering declarative sentences, questions (WH-, yes/no, tag, echo, negative), negation, passive voice, progressive, perfect tenses, modal complements, infinitive constructions, discourse markers, appended clauses, and more. The catalogue includes hand-authored constructions plus *systematic frame generators* (`extended_clause_frames`, `clause_frames_extended2`) that cross-product subjects, predicates, and adjuncts into thousands of guaranteed-grammatical skeletons.
- **Dynamic Lexicon**: Automatically detects and tags verb forms (`running`, `walked`, `eats`) and noun plurals (`cats`, `children`) using suffix rules, from ~2,550 base verbs, alongside ~81,000 singular and ~81,000 plural noun forms.
- **Context-Aware Disambiguation**: Resolves words with multiple parts of speech based on surrounding context. Rules cover Auxiliary preference after subject pronouns, VerbIng/NounSg after VerbBe, pre-nominal Adjective detection, and more than a dozen other context patterns.
- **Multi-Definition Words**: A dedicated disambiguation engine handles 60+ high-frequency ambiguous words (`run`, `fast`, `good`, `light`, `that`, WH-words, etc.) with context-sensitive rule cascades.
- **Dictionary + Thesaurus**: The same word list doubles as a lexical resource. `lexicon.thesaurus(word)` (or the `:thesaurus`/`:define`/`:syn`/`:ant` shell commands) returns consolidated definitions, synonyms, antonyms, and semantically-related words — drawing on an authored dataset, the multi-definition sense data, WordNet relations, and semantic-field grouping. The authored dataset alone now holds **15,000+ hand-curated entries** (≈4,700 adjectives, ≈5,200 verbs, ≈3,800 nouns, ≈1,300 adverbs), organized A–Z and by semantic category under `crates/lexicon-grammaticae/src/lexicon/thesaurus/`. When a word has no authored gloss, a fallback definition is synthesized from its structural relations (`a kind of fish`, `a part of a car`) so every word the engine reasons about stays definable.
- **Subject-Verb Agreement**: Full enforcement for be-verb forms (`am/is/are/was/were`), do-support (`does/do/did`), singular/plural agreement, and base-form selection after auxiliaries and negation.
- **Live Pattern Count**: The pattern count is read at runtime from the live lexicon — add new patterns and every binary reflects the new total automatically.
- **Interactive Shell** (`lg`): A user-friendly CLI for testing sentences in real time with color-coded pulse feedback and detailed word-tagging display. Ships with the engine; optional via the `shell` feature.
- **Grammar-Aware Conversational REPL** (`lexi`): Lexi validates your grammar as you chat, remembers what you tell it *across sessions*, reasons over a concept graph and always shows its derivation. It also browses the science knowledge base (`:element`, `:particle`). Run it with `make lexi`.
- **Sentence Generator** (`crates/lexicon-grammaticae/examples/generator.rs`): Generates valid random sentences from patterns using curated common-word lists, with two-pass subject detection for correct agreement in inverted constructions.
- **Audio-Visual Feedback**: Synchronized visual pulses and optional audio beeps — green for valid, yellow for warnings, red for errors.
- **Optional Learning Models** (`ml` feature): Three quarantined, off-by-default [Burn](https://burn.dev/) neural networks that *learn from* the engine and never modify it — see [Machine Learning](#machine-learning-optional):
  - a **grammaticality classifier** that learns from the validator's verdicts and scores how confident it is that a sentence is well-formed,
  - a **sentence generator** that learns the engine's POS-tag skeletons and composes fresh, validator-certified sentences, and
  - a **conversational-understanding model** that classifies each turn's *dialogue act* (greeting, question, statement, thanks, affirm, negate, …) with a confidence/abstention guard.
  All three speak up live in the `lexi_chat` REPL. The quarantine itself is enforced by `crates/lexicon-grammaticae/tests/quarantine.rs`, which fails the build if any model leaks into the engine.
- **Markdown Corpus Reader** (`markdown` feature): A quarantined, **dependency-free** reader that lets the engine ingest external Markdown. It strips front matter, headers, tables, media embeds, links, emphasis, and `[citation:N]` markers down to plain prose, splits it into sentences (with an abbreviation guard so `U.S.`/`Jr.` don't break a sentence), and feeds them to the `Validator` so Lexicon Grammaticae can *read* an arbitrary Markdown file or directory — see [Reading Markdown Corpora](#reading-markdown-corpora-optional).

---

## Getting Started

### Prerequisites

- **Rust 1.85+** (edition 2024). Install via [rustup.rs](https://rustup.rs/);
  `rust-toolchain.toml` puts you on `stable` automatically.
- **ALSA development headers** — required to *build*, not just to run. Lexi's
  shell uses `rodio` → `cpal` → `alsa-sys`, and without these the build fails
  with an `alsa-sys` error that does not mention the missing package:
  ```bash
  sudo apt-get install libasound2-dev pkg-config   # Debian/Ubuntu
  sudo pacman -S alsa-lib pkgconf                  # Arch/Manjaro
  ```
- **Voice (chatbot)**: Requires `espeak` for text-to-speech:
  ```bash
  sudo apt-get install espeak
  # Optional — better voice quality:
  sudo apt-get install espeak-mbrola mbrola-us1
  ```

### Installation

```bash
git clone https://codeberg.org/VulpesPhantasma/lexicon_grammaticae.git
cd lexicon_grammaticae

make lg            # the grammar validation shell
make lexi          # Lexi, the conversational REPL (persists what it learns)
make test          # the full suite
make help          # every target, with notes
```

Prefer plain cargo? The workspace ships aliases that bake in the rules below:

```bash
cargo lg           # = run --release -p lexicon_grammaticae --bin lg
cargo lexi         # = run --release -p lexi --bin lexi
cargo t            # = test --release --workspace
cargo probe probe_invariance    # run any diagnostic probe
```

> **Always build and test with `--release`.** This is not a performance
> preference. A debug build loads a 100k-word lexicon and instantiates ~127k
> patterns *per test binary*, which makes `cargo test` unusable rather than
> merely slow. Every Makefile target and cargo alias already does this.

The first build compiles all dependencies (a few minutes). Subsequent runs are
instant. For a known-good environment, `make docker` builds an image with the
system dependencies already in place.

---

## Grammar Shell

Run with `cargo run`. The shell loads the lexicon and pattern library, displays a statistics summary, then enters an interactive validation loop.

### Validation

```text
you > She has already finished the work.
  ✓ VALID
     she[Pro.subj]  has[V.sg]  already[Adv]  finished[V.past]  the[Det]  work[N.sg]
✓ Pattern matched:  perfect_pronoun_verbsg_adv_pastpart_det_noun

you > I am not a good person.
  ✓ VALID
     i[Pro.subj]  am[V.be]  not[Adv]  a[Det]  good[Adj]  person[N.sg]
✓ Pattern matched:  neg_cop_i_am_not_det_adj_noun

you > She is are happy.
  ✗ ERROR  No pattern match
     she[Pro.subj]  is[V.be]  are[V.be]  happy[Adj]
```

### Shell Commands

| Command | Description |
| :--- | :--- |
| `:help` | Show the command reference. |
| `:list` | Display all words in the lexicon. |
| `:stats` | Show the full lexicon statistics block. |
| `:patterns` | List all loaded grammatical patterns. |
| `:audio` | Open the audio settings submenu. |
| `:speed` | Open the animation speed submenu. |
| `:suggest <word>` | Get spelling suggestions using Levenshtein distance. |
| `:thesaurus <word>` | Show definitions, synonyms, antonyms, and related words. |
| `:define <word>` | Show dictionary definition(s) only. |
| `:syn <word>` | Show synonyms only. |
| `:ant <word>` | Show antonyms only. |
| `:calc <expression>` | Algebraic calculator + calculus engine (see below). |
| `:clear` | Clear the word-type cache. |
| `:quit` / `:exit` | Exit the shell. |

### Calculator & Calculus (`:calc`)

A self-contained computer-algebra engine (no external dependencies) that parses,
simplifies, and evaluates expressions. Type `:calc` with no argument for inline
help. Constants `pi`, `e`, `tau` and functions `sin cos tan ln log exp sqrt asin
atan sinh ...` are recognised; implicit multiplication (`2x`, `(x+1)(x-1)`) works.

| Command | Result |
| :--- | :--- |
| `:calc 2*(3+4)` | `14` |
| `:calc x + 2x + 1` | `3*x + 1` |
| `:calc expand (x+1)^2` | `x^2 + 2*x + 1` |
| `:calc solve 2x + 3 = 7` | `x = 2` |
| `:calc solve x^2 - 5x + 6 = 0` | `x = 3,  x = 2` |
| `:calc d/dx x^2` | `2*x` |
| `:calc diff x*sin(x)` | `sin(x) + x*cos(x)` |
| `:calc integrate x^2` | `x^3/3 + C` |
| `:calc integrate x^2 from 0 to 1` | `0.333333` |
| `:calc lim x->0 sin(x)/x` | `1` |
| `:calc taylor exp(x) order 5` | `x^5/120 + x^4/24 + x^3/6 + x^2/2 + x + 1` |

The matching grammar patterns also let the validator accept spoken-math English
such as *"the derivative of x is y"* or *"what is the derivative of x"*.

The validator additionally recognises **arithmetic statements** written with
symbols, number words, or any mix — `2 + 2 = 4`, `two plus two equals four`, and
`2 plus two = four` all validate. (Non-math sentences are never misread as
arithmetic, since every token must be a number or operator for the rule to fire.)

### Audio Submenu (`:audio`)

| Key | Action |
| :--- | :--- |
| `A` | Toggle audio on/off. |
| `+` / `-` | Increase/decrease volume by 5%. |
| `S` | Set a custom pulse speed (50–1000 ms). |
| `T` | Play a test sequence. |
| `B` | Return to the main shell. |

---

## Chatbot

Run with `make lexi` (or `cargo lexi`). **Lexi** is a grammar-aware conversational assistant. It validates your grammar as you chat and reports the live pattern count at startup.

<video src="https://codeberg.org/VulpesPhantasma/lexicon_grammaticae/raw/branch/main/lexi_example.mp4" controls width="100%"></video>

### Chatbot Commands

| Command | Description |
| :--- | :--- |
| `:help` | Show detailed help. |
| `:memory` | Show conversation memory. |
| `:clear` | Clear conversation history. |
| `:patterns` | List all grammar patterns. |
| `:count` | Display the exact number of patterns loaded. |
| `:grammar` | Toggle inline grammar feedback on/off. |
| `:voice` | Toggle voice output. |
| `:rate <0.5–2.0>` | Set speaking speed. |
| `:pitch <0–99>` | Set voice pitch. |
| `:quit` / `:exit` | Exit. |

---

## Sentence Generator

Run with `cargo run --example generator`. Generates random grammatically valid sentences across all pattern categories using curated common-word lists and two-pass subject detection.

```text
DECLARATIVE SENTENCES
 1. She walked to the store.
 2. The dog is sleeping quietly.
 3. We have finished the work.

APPENDED CLAUSES (Or am I?, Or so I thought, ...)
 1. Or am I?
 2. Or so I thought.
 3. Not that it matters.

DISCOURSE MARKERS (All things considered, ...)
 1. All things considered
 2. Little did I know
 3. In other words
```

---

## Machine Learning (Optional)

Three **quarantined**, opt-in [Burn](https://burn.dev/) models are built *on top
of* the grammar engine — one that judges grammaticality, one that generates
sentences, and one that understands a conversation. All three obey the same
strict contract:

- **Off by default.** Burn is an optional dependency behind the `ml` Cargo
  feature. A plain `cargo build` / `cargo test` never compiles any model, so the
  engine is completely unaffected.
- **Never modify the engine.** They live in `crates/lexicon-grammaticae/src/ml/`,
  `crates/lexicon-grammaticae/src/textgen/` and `crates/lexi/src/convo/`, and are
  pulled into the examples via `#[path]`, so the library and
  binary are never touched. They only *read* the public engine API (the
  `Validator`'s verdicts and POS tags, the pattern catalogue, the lexicon); their
  sole output is their own learned weights under each module's `model/` folder.
- **CPU only.** Use Burn's `ndarray` backend — no GPU or driver dependencies.
- **Enforced, not just promised.** `crates/lexicon-grammaticae/tests/quarantine.rs` (a plain `cargo test`,
  no Burn) fails if any model is declared in `lib.rs`/`main.rs`, links Burn
  outside the quarantine, takes a mutable borrow of engine state, writes outside
  its own `model/` folder, or drops its required `ml`-feature gate.

### 1. Grammaticality classifier (`crates/lexicon-grammaticae/src/ml/`)

The trainer synthesizes sentences (template fills, word-order corruptions, random
bags) with vocabulary drawn live from the lexicon, asks the `Validator` whether
each is grammatical, encodes each as **order-aware POS features** — unigrams +
bigrams + length + first/last-tag one-hots + 20 hand-built syntactic scalars
(subject/verb presence, subject-precedes-verb order, well-formed PP/NP rates,
dangling boundaries, …) — and trains a 3-layer MLP. It reaches **~94 % validation
accuracy** and exposes a confidence score (`predict_proba`).

```bash
cargo run --release --example ml_grammar --features ml
```

```text
Training:
  epoch 20  loss 0.5579  train_acc 0.830  val_acc 0.815
  epoch 60  loss 0.2313  train_acc 0.924  val_acc 0.924
  epoch 80  loss 0.1705  train_acc 0.949  val_acc 0.944

Learned judgments:
  ✓ model: grammatical    (validator: true)   "the dog barked"
  ✓ model: ungrammatical  (validator: false)  "big is dog the"
Saved weights to <workspace>/crates/lexicon-grammaticae/src/ml/model/grammar.postcard
```

### 2. Sentence generator (`crates/lexicon-grammaticae/src/textgen/`)

A *hybrid* generative model. A small Burn MLP — a **neural n-gram over POS tags** —
learns sentence *skeletons* from the engine's own declarative patterns (10,000+
distinct). To generate, it samples a skeleton, *realizes* it by filling content
slots with random lexicon words (function slots chosen number-/context-aware), and
keeps only candidates the `Validator` certifies grammatical. The result is novel,
guaranteed-grammatical sentences (semantics are not modeled — the words are random).

```bash
cargo run --release --example textgen --features ml
```

```text
Learned from 10339 distinct sentence skeletons.
  epoch 200  loss 1.1797  next-tag acc 0.538

Generated sentences (sampled -> realized -> validated):
  • The fossil crept.
  • They were blissful.
  • My blithe identity will circumscribe hamlets by that scan.
Saved skeleton model to <workspace>/crates/lexicon-grammaticae/src/textgen/model/skeleton.postcard
```

### 3. Conversational understanding (`crates/lexi/src/convo/`)

A **dialogue-act classifier**: where the other two judge and produce single
sentences, this one *comprehends* a conversational turn, labelling its
communicative intent across ten acts — greeting, farewell, thanks, well-being,
identity, capability, affirm, negate, question, statement (mirroring the
rule-based moves Lexi already recognises, but learned). The trainer synthesises
utterances from per-act templates (content words drawn live from the lexicon),
encodes each as a **hashed lexical bag + first-word hash + coarse POS + cue
scalars**, and trains a 3-layer MLP to **~98 % validation accuracy**. A guardrail
layer (`crates/lexi/src/convo/guard.rs`) wraps inference so the model abstains — returning
`Uncertain`/`Empty` instead of a confident wrong guess — on empty,
out-of-distribution, or low-confidence/near-tie input.

```bash
cargo run --release --example convo --features ml
```

```text
Understood dialogue acts:
  greeting     ( 96.3%)  "good evening everyone"
  question     ( 99.1%)  "what is a mountain"
  statement    ( 99.8%)  "the small cat slept"
Saved weights to <workspace>/crates/lexi/src/convo/model/intent.postcard
```

### Use them in the chat REPL

With `--features ml`, `lexi_chat` loads all three models:

```bash
cargo run --example lexi_chat --features ml
```

- The **understanding model** reads each turn's dialogue act (shown as a dim
  `· understood as …` aside). When the rules don't recognise a turn but it
  confidently reads a social move, it answers that move — and a confident
  *negate* overrides the rule backbone (so "no thanks" is declined, not thanked).
- The **classifier becomes an active voice**: instead of canned grammar feedback,
  Lexi reacts to how well-formed your sentence is *and how confident it is*, and
  speaks up when its trained ear disagrees with the rule engine (quoting its
  confidence). Knowledge answers and small talk pass through untouched.
- The **generator** is on tap via the `:gen` command — Lexi composes and speaks a
  fresh, validated sentence.

Without `--features ml`, `lexi_chat` behaves exactly as before — all three models
are compiled out entirely.

---

## Reading Markdown Corpora (Optional)

A fourth **quarantined**, opt-in capability lets the engine *read* external
Markdown. Like the ML models it is off by default (behind the `markdown` Cargo
feature) and lives entirely outside the default build — `crates/lexicon-grammaticae/src/markdown/` is pulled into
`crates/lexicon-grammaticae/examples/markdown.rs` via `#[path]` and is **never** referenced by `lib.rs` or
the binary — but unlike them it adds **no dependencies at all** (pure `std`). A
plain `cargo build` / `cargo test` never compiles it.

The reader parses a Markdown file (or every `*.md` under a directory) into plain
prose: it strips YAML front matter, headers, tables, image/audio embeds, links,
emphasis, blockquotes, list markers, and `[citation:N]` markers, then splits the
result into sentences — with an abbreviation/acronym guard so `"U.S. Capitol"`
and `"Jr."` don't split a sentence. It returns a `Document` exposing the
front-matter `title`/`tags`, the plain `text`, and the extracted `sentences`. The
example then hands those sentences to the engine's own `Validator`, so the engine
can read an arbitrary corpus and judge each sentence — strictly read-only.

```bash
# one file: detailed view + a sample of engine verdicts
cargo run --example markdown --features markdown -- path/to/file.md

# a whole directory: recursive corpus statistics
cargo run --example markdown --features markdown -- path/to/corpus/
```

```text
Reading 103 Markdown files under ./corpus:

    56 sentences    1165 words   some/article.md
    15 sentences     219 words   some/speech.md
     ...
Total: 103 files, 2054 sentences, 37475 words read from Markdown.
```

---

## Pattern Coverage

Patterns are organized into modules under `crates/lexicon-grammaticae/src/patterns/`. Each module targets a specific grammatical domain:

| Module | Coverage |
| :--- | :--- |
| `copular.rs` | Subject + be + adjective/noun |
| `transitive.rs` | SVO, ditransitive, prepositional verbs, intransitive+adverb |
| `negation.rs` | Core negation (not, n't, never) |
| `negation_extended.rs` | Negated noun predicates, adj+noun, location, perfect, progressive, modal |
| `progressive.rs` | Be + VerbIng, past progressive, progressive+adverb |
| `passive.rs` + `passive_expanded.rs` | Be + past participle, with and without agent |
| `questions/` | WH-, yes/no, tag, echo, alternative, negative, rhetorical |
| `modal_perfect.rs` | Must/might/should + have + past participle |
| `conditional.rs` + `conditional_expanded.rs` | If/unless/provided clauses |
| `relative_clauses.rs` | Who/which/that relative clauses |
| `appended_clauses.rs` | "Or am I?", "or so I thought", "not that it matters", "then again" |
| `discourse_markers.rs` | "All things considered", "little did I know", "by and large", locative inversion |
| `sentence_extensions.rs` | Perfect tenses, modal complements, adverb-initial, prep openers, coordinated VPs, time expressions, passive+agent |
| `hedging.rs` | Epistemic modals, seem/appear, modal+verb+adv/adj |
| `emphasis.rs` | IT-clefts, WH-clefts, inversion, do-emphasis |
| `inversion.rs` | Negative adverbial inversion, locative inversion |
| `subjunctive.rs` | Were/had conditionals |
| `idioms.rs` + `fixed_expressions.rs` + `phrasal_verbs.rs` | Idiomatic constructions |
| `collocations.rs` + `corpus_ngrams.rs` | Common word pairings and n-gram sequences |

---

## Examples

**Valid Sentences:**

- `"I am not a doctor."` — negated copular with noun predicate
- `"She is not a good teacher."` — negated copular with adjective+noun
- `"They are learning fast."` — progressive with trailing adjective
- `"Did she call you?"` — past yes/no question with object
- `"Or am I?"` — rhetorical appended clause
- `"All things considered"` — participial discourse marker
- `"Little did I know"` — dramatic fronted inversion
- `"He must have left early."` — modal perfect
- `"She has already finished the work."` — perfect with medial adverb
- `"In the morning she reads the news."` — prepositional-phrase opener
- `"He wants to learn the truth."` — infinitive complement
- `"The dog was chased by a cat."` — passive with agent

**Invalid Sentences (correctly rejected):**

- `"She is are happy."` → double be-verb agreement error
- `"I are tired."` → subject-verb agreement error
- `"Him walk fast."` → object pronoun in subject position

---

## Architecture

The workspace root holds the two crates plus the developer environment:

```text
.
├── Cargo.toml              # [workspace] — members, shared dep versions, profiles
├── Makefile                # every entry point (make help)
├── Dockerfile              # reproducible build/test image (ALSA preinstalled)
├── rust-toolchain.toml     # channel + components (stable; MSRV lives in Cargo.toml)
├── .cargo/config.toml      # aliases that bake in --release
├── .githooks/pre-commit    # fast gates (make hooks to install)
├── .forgejo/workflows/     # CI (Codeberg/Forgejo; GitHub-Actions-compatible syntax)
├── crates/
│   ├── lexicon-grammaticae/    # the ENGINE  (details below)
│   └── lexi/                   # the AGENT
│       ├── src/
│       │   ├── lib.rs          # agent library entry point
│       │   ├── main.rs         # the `lexi` chatbot binary (was examples/lexi_chat.rs)
│       │   ├── memory/         # persistent long-term store (survives restarts)
│       │   ├── concepts/       # walkable taxonomy + learned facts
│       │   ├── reasoning/      # three-valued verdicts that carry their derivation
│       │   ├── planning/       # goal/step structure over the same knowledge
│       │   ├── science/        # particle ontology + the 118-element periodic table
│       │   ├── ethics/         # conduct layer
│       │   ├── answer/         # the conversational AI (reply_with_mind → thinking)
│       │   └── convo/          # quarantined Burn dialogue-act model (`ml` feature)
│       ├── examples/           # lexi, lexi_chat, reasoning/dialogue probes
│       └── tests/              # concepts, reasoning, planning, thinking, memory, …
└── history_files/          # corpus for prose_scan — a SEPARATE, gitignored repo
```

The engine crate:

```text
crates/lexicon-grammaticae/
├── src/
├── lib.rs                  # Library entry point
├── main.rs                 # the `lg` shell: UI and audio-visual logic (feature "shell")
├── validator_cli.rs        # terminal front-end for validation output (feature "shell")
├── validator.rs            # Core validation logic with agreement checking
├── lexicon/
│   ├── mod.rs              # Lexicon struct, WordType enum, disambiguation, caching
│   ├── common.rs           # Core words (pronouns, be-verbs, auxiliaries, determiners)
│   ├── multi_def_speech.rs # 60+ ambiguous words with context-sensitive disambiguation
│   ├── verbs/              # Verb subsystem (dynamic detection from ~2,550 bases)
│   │   ├── irregular.rs    # Irregular verb paradigms
│   │   ├── rules.rs        # Suffix-rule engine (ing/s/ed generation)
│   │   └── sublexicon.rs   # ~1,000 base verbs (A–Z)
│   ├── nouns/              # Noun subsystem (plurals, ~81,000 forms)
│   │   ├── rules.rs        # Plural detection heuristics
│   │   └── sublexicon/     # Abstract, animals, body, food, health, nature, objects,
│   │                       # people, places, transport
│   ├── adjectives/         # 22,800+ adjectives (age, color, emotion, quality, etc.)
│   ├── adverbs/            # 2,150+ adverbs (manner, time, place, degree, frequency, etc.)
│   ├── prepositions/       # 776 prepositions (simple, compound, spatial, temporal, etc.)
│   ├── numbers/            # Cardinal, ordinal, fractional number forms
│   ├── thesaurus/          # Authored dictionary/thesaurus dataset (15,000+ entries)
│   │   ├── mod.rs          # Lookup, sense merging, synthesized-gloss fallback
│   │   ├── adjectives/     # ≈4,700 adjective entries, split a.rs–z.rs
│   │   ├── verbs/          # ≈5,200 verb entries, split a.rs–z.rs
│   │   ├── nouns/          # ≈3,800 noun entries by category (animals, body, food,
│   │   │                   # nature, places, occupations, technology, …)
│   │   ├── adverbs/        # ≈1,300 adverb entries, split a.rs–z.rs
│   │   └── concrete.rs     # Everyday-noun definitions that beat the field fallback
│   └── semantics/          # Semantic analysis, coherence scoring, sentiment
├── ml/                     # Quarantined Burn classifier (off by default; `ml` feature)
│   ├── mod.rs              # Quarantine contract + module wiring
│   ├── features.rs         # POS encoding: unigrams/bigrams + boundary + syntactic scalars
│   ├── data.rs             # Labeled dataset from Validator verdicts (lexicon-drawn vocab)
│   ├── model.rs            # Burn MLP definition
│   ├── train.rs            # Training loop, save/load, predict + predict_proba
│   └── model/grammar.postcard   # Trained weights (the module's only output)
├── textgen/                # Quarantined Burn sentence generator (off by default; `ml`)
│   ├── mod.rs              # Quarantine contract + POS-tag token vocabulary
│   ├── corpus.rs           # POS-tag skeletons read from the pattern catalogue
│   ├── model.rs            # Burn MLP (neural n-gram over POS tags)
│   ├── train.rs            # Training loop, save/load, temperature sampling
│   ├── realize.rs          # Fill a skeleton with lexicon words (agreement-aware)
│   └── model/skeleton.postcard  # Trained weights (the module's only output)
├── markdown/                # Quarantined Markdown reader (off by default; `markdown` feature)
│   └── mod.rs              # Dependency-free .md → front matter + plain text + sentences
├── patterns/
│   ├── mod.rs              # Pattern coordinator (loads all modules, prints count)
│   ├── [160+ pattern modules — see Pattern Coverage table above]
│   └── errors/             # Error-detection patterns (agreement, article, perfect tense)
├── decisions/              # Word selection logic for the generator
│   ├── verb_selector.rs    # Agreement-aware verb selection
│   ├── subject_selector.rs # Subject word selection
│   └── determiner_selector.rs # Article selection (a/an/the)
└── examples/
    ├── generator.rs        # Random valid sentence generator (rule-based)
    ├── prose_scan.rs       # Corpus diagnostic (`--features markdown`) — see `make corpus`
    ├── ml_grammar.rs       # Trainer for the grammaticality classifier (`--features ml`)
    ├── textgen.rs          # Trainer for the neural sentence generator (`--features ml`)
    ├── markdown.rs         # Reads a Markdown file/corpus into the engine (`--features markdown`)
    ├── diagnose_patterns.rs
    └── probe_*.rs          # ~45 diagnostic probes — `make probes` lists them

crates/lexicon-grammaticae/tests/quarantine.rs
    Executable guardrails enforcing the ML quarantine ACROSS the workspace: the
    engine owns `ml/` and `textgen/`, Lexi owns `convo/`, and the promise that
    Burn never reaches a default build has to hold for both.
```

The Lexi crate's trainer for the dialogue-act classifier lives at
`crates/lexi/examples/convo.rs` (`--features ml`); its model code is
`crates/lexi/src/convo/`.

### Key Components

- **`Lexicon`**: A `HashMap<String, Vec<WordType>>` mapping words to their possible parts of speech. Includes context-aware type resolution, a static word-type cache, and agreement checking via `match_slots`.
- **`WordType`**: An enum of all grammatical categories (`NounSg`, `VerbPl`, `Auxiliary`, `Determiner`, `VerbBe`, `VerbBase`, etc.).
- **`Pattern`**: A named sequence of required/optional `Slot`s with priority and purpose (`Sentence`, `Question`, `Negative`, `Fragment`, `ValidFragment`, `EchoQuestion`).
- **`PatternPurpose`**: Guides which pattern pool the validator searches first, enabling the validator to distinguish questions from declarations from fragments without re-matching everything.
- **Dynamic Detection**: `verbs/rules.rs` and `nouns/rules.rs` use suffix stripping and rule-based heuristics to identify derived forms without explicit dictionary entries.
- **Disambiguation**: `multi_def_speech.rs` provides context-sensitive type selection for ambiguous words, with eight cascading rules (auxiliary preference, determiner-noun, pre-nominal adjective, before-noun detection, after-preposition, after-"to" infinitive, adverb guard, default).

---

## Dependencies

Versions are declared once, in the workspace root's `[workspace.dependencies]`,
so the two crates cannot drift apart.

**Engine** (`lexicon_grammaticae`) — deliberately light. No audio, no terminal
line-editing, nothing conversational:

| Crate | Purpose |
| :--- | :--- |
| [`colored`](https://crates.io/crates/colored) | Terminal text coloring for syntax highlighting and status indicators. |
| [`once_cell`](https://crates.io/crates/once_cell) | Lazy static initialization for caches and constant data. |
| [`rand`](https://crates.io/crates/rand) | Random number generation for the sentence generator. |
| [`chrono`](https://crates.io/crates/chrono) | Timestamps for validation logging. |
| `cfg-if` | Conditional compilation macros for cross-platform compatibility. |
| [`burn`](https://crates.io/crates/burn) *(optional, `ml`)* | Deep-learning framework for the quarantined grammaticality and sentence-generation models. Never compiled unless `--features ml` is passed. |
| [`postcard`](https://crates.io/crates/postcard) *(optional, `ml`)* | Weight serialization for those models. |

**Agent** (`lexi`) — everything above, via the engine, plus:

| Crate | Purpose |
| :--- | :--- |
| [`rodio`](https://crates.io/crates/rodio) | Audio playback for beep sounds on validation results. **Needs ALSA headers at build time** — see Prerequisites. |
| [`rustyline`](https://crates.io/crates/rustyline) | Line editing and history in the REPL. |
| [`messagio`](https://codeberg.org/VulpesPhantasma/messagio) | Enhanced messaging and audio-visual effects (pulsing, spinners, sound). |
| [`burn`](https://crates.io/crates/burn) *(optional, `ml`)* | The quarantined dialogue-act model. |

---

## Development

`make help` lists everything. The targets worth knowing:

| Command | What it does |
| :--- | :--- |
| `make test` | The gate: full suite, both crates, release. |
| `make test-fast` | Everything *except* the ~6-minute pattern ratchet — the inner loop. |
| `make ratchet` | Just the invariants (see below). |
| `make corpus` | Corpus reject measurement over `history_files/`. |
| `make corpus-drift` | Standing lexicon↔thesaurus POS-drift detectors. Run first in any vocabulary session. |
| `make probes` | Lists the ~50 diagnostic probes in both crates. |
| `make engine-only` | Builds the engine as a pure library — proves it needs no front-end. |
| `make hooks` | Installs the pre-commit hook (fast gates only). |
| `make docker` / `make docker-test` | Build and test in a known-good image. |
| `make lint` / `make fmt-check` | Advisory reports — deliberately **not** gates. |

### The invariants

Three tests carry this project's real guarantees, and they are worth
understanding before changing engine behaviour:

- **`generated_corpus::every_pattern_has_a_validating_instance`** — a *ratchet at
  zero*. It instantiates every one of the ~127k patterns and validates it; any
  failure is a regression. It catches false **rejects** only.
- **`negative_corpus`** — the other side. `MUST_REJECT` is a precision ratchet at
  zero, `MUST_ACCEPT` is its recall counterweight, and `KNOWN_OVER_ACCEPTED` is a
  quarantine of open precision bugs that can only ever *shrink*: fix one and the
  test fails until you promote it.
- **`quarantine`** — enforces the ML contract across the workspace. The
  quarantined Burn models are sealed, read-only observers that may never link
  into a default build.

### House style

**Probe first.** Write a throwaway `probe_*.rs`, measure the real failure, then
fix — guessing at causes costs more than the probe does. Pair every probe case
with a control that isolates the one variable you are testing; several "obvious"
bugs here have turned out to be a different bug wearing a hat.

Better still, write a **property** probe: apply a transformation that provably
cannot change the tags (wrapping a word in quotes the tokenizer strips, say),
and report any pair whose tags agree but whose verdict does not. Every such
report is a bug by construction, with the control built into the pairing.
`crates/lexicon-grammaticae/examples/probe_invariance.rs` is the worked example.

Lint and formatting are advisory on purpose: ~61 build warnings predate the
tooling (mostly dead code and unused imports) and the tree sits ~6k hunks from
default rustfmt style. Gating on either *today* would paint CI red for reasons
unrelated to the change under review, which teaches people to ignore it. The
warning gate is worth switching on once those 61 are cleared.

---

## Contributing

Contributions are welcome. Areas for improvement:

- **New Patterns**: Register new patterns in `init_patterns()` and they are picked up automatically by the shell, the chat REPL, and the generator.
- **Disambiguation Rules**: Extend `lexicon/multi_def_speech.rs` or `resolve_with_context` in `lexicon/mod.rs` for finer-grained context handling.
- **Performance**: Swap the `HashMap` for `ahash` or `fxhash` for faster word lookups.
- **Serialization**: Add `serde` support to serialize the compiled lexicon and reduce startup time.
- **Test Coverage**: Add unit tests for edge cases in verb/noun suffix detection, pattern matching, and agreement checking.

Before you start: `make hooks` installs the pre-commit gate, and `make help`
lists every entry point. Before you push: `make test`.

Two rules that are easy to get wrong and expensive to debug:

- **Always `--release`.** A debug build loads a 100k-word lexicon and
  instantiates ~127k patterns per test binary. Every Makefile target and cargo
  alias already handles this.
- **Test tagger changes by asserting TAGS, not `is_valid`.** Most sentences
  validate under either tagging, so an `is_valid`-only test passes with your
  change stubbed out and tests nothing. Verify a new test *fails* when you stash
  the fix.

Please open an issue or submit a pull request on Codeberg.

---

## License

This project is licensed under the **GNU General Public License v3.0** — see [gnu_license.md](gnu_license.md) for details.

You are free to use, modify, and distribute this software commercially, provided that derivative works are also licensed under GPLv3 and all source changes are disclosed.

---

## Acknowledgements

- Built with Rust and its amazing ecosystem.
- Inspired by traditional grammar checkers (e.g., LanguageTool) and modern NLP techniques.
- Audio effects powered by the `rodio` crate.
- Terminal effects powered by the `colored` and `messagio` crates.
- Voice output powered by `espeak`.

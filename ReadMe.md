# Lexicon Grammaticae

**A real-time English grammar validation library and interactive shell with dynamic lexicon loading and audio-visual feedback.**

Lexicon Grammaticae is a Rust-based NLP tool that validates English sentences against a comprehensive set of grammatical patterns. It features a dynamic lexicon that detects verb conjugations (`-ing`, `-ed`, `-s`) and noun plurals on the fly, a context-aware word disambiguation engine, a rich pattern-matching system covering 4,250+ grammatical structures, an interactive grammar shell, and a grammar-aware chatbot — both with synchronized audio-visual feedback.

<video src="https://codeberg.org/VulpesPhantasma/lexicon_grammaticae/raw/branch/main/lexicon_grammaticae_example.mp4" controls width="100%"></video>

---

## Features

- **4,250+ Grammar Patterns** covering declarative sentences, questions (WH-, yes/no, tag, echo, negative), negation, passive voice, progressive, perfect tenses, modal complements, infinitive constructions, discourse markers, appended clauses, and more.
- **Dynamic Lexicon**: Automatically detects and tags verb forms (`running`, `walked`, `eats`) and noun plurals (`cats`, `children`) using suffix rules, with ~18,000 generated verb forms and 6,800 noun forms.
- **Context-Aware Disambiguation**: Resolves words with multiple parts of speech based on surrounding context. Rules cover Auxiliary preference after subject pronouns, VerbIng/NounSg after VerbBe, pre-nominal Adjective detection, and more than a dozen other context patterns.
- **Multi-Definition Words**: A dedicated disambiguation engine handles 60+ high-frequency ambiguous words (`run`, `fast`, `good`, `light`, `that`, WH-words, etc.) with context-sensitive rule cascades.
- **Dictionary + Thesaurus**: The same word list doubles as a lexical resource. `lexicon.thesaurus(word)` (or the `:thesaurus`/`:define`/`:syn`/`:ant` shell commands) returns consolidated definitions, synonyms, antonyms, and semantically-related words — drawing on an authored dataset, the multi-definition sense data, WordNet relations, and semantic-field grouping.
- **Subject-Verb Agreement**: Full enforcement for be-verb forms (`am/is/are/was/were`), do-support (`does/do/did`), singular/plural agreement, and base-form selection after auxiliaries and negation.
- **Live Pattern Count**: The pattern count is read at runtime from the live lexicon — add new patterns and every binary reflects the new total automatically.
- **Interactive Shell** (`lexi`): A user-friendly CLI for testing sentences in real time with color-coded pulse feedback and detailed word-tagging display.
- **Grammar-Aware Chatbot** (`chatbot`): A conversational assistant that validates grammar as you chat, remembers your name and topics, and optionally speaks responses via `espeak`.
- **Sentence Generator** (`examples/generator.rs`): Generates valid random sentences from patterns using curated common-word lists, with two-pass subject detection for correct agreement in inverted constructions.
- **Audio-Visual Feedback**: Synchronized visual pulses and optional audio beeps — green for valid, yellow for warnings, red for errors.
- **Optional Learning Model** (`ml` feature): A quarantined, off-by-default [Burn](https://burn.dev/) neural network that *learns* grammaticality from the engine. It reads the validator's verdicts to train a small classifier and never modifies the engine — see [Machine Learning](#machine-learning-optional).

---

## Getting Started

### Prerequisites

- **Rust**: Install via [rustup.rs](https://rustup.rs/) (MSRV: 2021 edition).
- **Audio (shell)**: Uses `rodio`. On Linux you may need `alsa` or `pulseaudio` dev libraries.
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
cargo run               # grammar shell
cargo run --example generator   # random sentence generator
```

The first build compiles all dependencies (a few minutes). Subsequent runs are instant.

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

Run with `cargo run --example chatbot`. The chatbot, **Lexi**, is a grammar-aware conversational assistant. It validates your grammar as you chat and reports the live pattern count at startup.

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

A **quarantined**, opt-in machine-learning module trains a small [Burn](https://burn.dev/)
neural network to judge whether a sentence is grammatical. It is a strictly
read-only *observer* of the grammar engine:

- **Off by default.** Burn is an optional dependency behind the `ml` Cargo
  feature. A plain `cargo build` / `cargo test` never compiles it, so the engine
  is completely unaffected.
- **Never modifies the engine.** The model lives in `src/ml/` (adjacent to
  `lib.rs`/`main.rs`) and is pulled into the examples via `#[path]`, so the
  library and binary are never touched. It only *reads* the `Validator`'s
  verdicts and POS tags; its sole output is its own learned weights in
  `src/ml/model/grammar.bin`.
- **CPU only.** Uses Burn's `ndarray` backend — no GPU or driver dependencies.

**What it learns.** A grammaticality classifier. The trainer synthesizes
sentences (template fills, word-order corruptions, random bags), asks the
existing `Validator` whether each is grammatical, encodes each as order-aware
part-of-speech features (POS unigrams + bigrams), and trains a 3-layer MLP. It
runs automatically and reports loss/accuracy each epoch.

### Train it (runs automatically as it learns)

```bash
cargo run --release --example ml_grammar --features ml
```

```text
Training:
  epoch  1  loss 0.6929  train_acc 0.502  val_acc 0.492
  epoch 20  loss 0.6660  train_acc 0.866  val_acc 0.868
  epoch 40  loss 0.5877  train_acc 0.899  val_acc 0.880

Learned judgments:
  ✓ model: grammatical    (validator: true)   "the dog barked"
  ✓ model: ungrammatical  (validator: false)  "big is dog the"
Saved weights to src/ml/model/grammar.bin
```

### Use it in the chat REPL

Once trained, `lexi_chat` can load the model and annotate each turn with its
verdict (still off unless you ask for it):

```bash
cargo run --example lexi_chat --features ml
```

Without `--features ml`, `lexi_chat` behaves exactly as before — the ML code is
compiled out entirely.

---

## Pattern Coverage

Patterns are organized into modules under `src/patterns/`. Each module targets a specific grammatical domain:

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

```text
src/
├── lib.rs                  # Library entry point
├── main.rs                 # CLI shell, UI, and audio-visual logic
├── validator.rs            # Core validation logic with agreement checking
├── lexicon/
│   ├── mod.rs              # Lexicon struct, WordType enum, disambiguation, caching
│   ├── common.rs           # Core words (pronouns, be-verbs, auxiliaries, determiners)
│   ├── multi_def_speech.rs # 60+ ambiguous words with context-sensitive disambiguation
│   ├── verbs/              # Verb subsystem (dynamic detection, ~18,000 generated forms)
│   │   ├── irregular.rs    # Irregular verb paradigms
│   │   ├── rules.rs        # Suffix-rule engine (ing/s/ed generation)
│   │   └── sublexicon.rs   # ~1,000 base verbs (A–Z)
│   ├── nouns/              # Noun subsystem (plurals, ~6,800 forms)
│   │   ├── rules.rs        # Plural detection heuristics
│   │   └── sublexicon/     # Abstract, animals, body, food, health, nature, objects,
│   │                       # people, places, transport
│   ├── adjectives/         # 1,700+ adjectives (age, color, emotion, quality, etc.)
│   ├── adverbs/            # 1,300+ adverbs (manner, time, place, degree, frequency, etc.)
│   ├── prepositions/       # 776 prepositions (simple, compound, spatial, temporal, etc.)
│   ├── numbers/            # Cardinal, ordinal, fractional number forms
│   └── semantics/          # Semantic analysis, coherence scoring, sentiment
├── ml/                     # Quarantined Burn ML module (off by default; `ml` feature)
│   ├── mod.rs              # Quarantine contract + module wiring
│   ├── features.rs         # POS unigram/bigram sentence encoding
│   ├── data.rs             # Builds a labeled dataset from Validator verdicts
│   ├── model.rs            # Burn MLP definition
│   ├── train.rs            # Training loop, save/load, prediction
│   └── model/grammar.bin   # Trained weights (the module's only output)
├── patterns/
│   ├── mod.rs              # Pattern coordinator (loads all modules, prints count)
│   ├── [160+ pattern modules — see Pattern Coverage table above]
│   └── errors/             # Error-detection patterns (agreement, article, perfect tense)
├── decisions/              # Word selection logic for the generator
│   ├── verb_selector.rs    # Agreement-aware verb selection
│   ├── subject_selector.rs # Subject word selection
│   └── determiner_selector.rs # Article selection (a/an/the)
└── examples/
    ├── generator.rs        # Random valid sentence generator
    ├── chatbot.rs          # Grammar-aware conversational chatbot (Lexi)
    ├── lexi_chat.rs        # Chat REPL (optionally loads the ML model via `--features ml`)
    ├── ml_grammar.rs       # ML trainer for the grammaticality classifier (`--features ml`)
    ├── diagnose_patterns.rs
    └── lexi.rs
```

### Key Components

- **`Lexicon`**: A `HashMap<String, Vec<WordType>>` mapping words to their possible parts of speech. Includes context-aware type resolution, a static word-type cache, and agreement checking via `match_slots`.
- **`WordType`**: An enum of all grammatical categories (`NounSg`, `VerbPl`, `Auxiliary`, `Determiner`, `VerbBe`, `VerbBase`, etc.).
- **`Pattern`**: A named sequence of required/optional `Slot`s with priority and purpose (`Sentence`, `Question`, `Negative`, `Fragment`, `ValidFragment`, `EchoQuestion`).
- **`PatternPurpose`**: Guides which pattern pool the validator searches first, enabling the validator to distinguish questions from declarations from fragments without re-matching everything.
- **Dynamic Detection**: `verbs/rules.rs` and `nouns/rules.rs` use suffix stripping and rule-based heuristics to identify derived forms without explicit dictionary entries.
- **Disambiguation**: `multi_def_speech.rs` provides context-sensitive type selection for ambiguous words, with eight cascading rules (auxiliary preference, determiner-noun, pre-nominal adjective, before-noun detection, after-preposition, after-"to" infinitive, adverb guard, default).

---

## Dependencies

| Crate | Purpose |
| :--- | :--- |
| [`colored`](https://crates.io/crates/colored) | Terminal text coloring for syntax highlighting and status indicators. |
| [`rodio`](https://crates.io/crates/rodio) | Audio playback for beep sounds on validation results. |
| [`once_cell`](https://crates.io/crates/once_cell) | Lazy static initialization for caches and constant data. |
| [`messagio`](https://codeberg.org/VulpesPhantasma/messagio) | Enhanced messaging and audio-visual effects (pulsing, spinners, sound). |
| [`rand`](https://crates.io/crates/rand) | Random number generation for the sentence generator and chatbot. |
| `cfg-if` | Conditional compilation macros for cross-platform compatibility. |
| [`burn`](https://crates.io/crates/burn) *(optional, `ml` feature)* | Deep-learning framework for the quarantined grammaticality model. Not compiled unless `--features ml` is passed. |

---

## Contributing

Contributions are welcome. Areas for improvement:

- **New Patterns**: Register new patterns in `init_patterns()` and they are picked up automatically by the shell, chatbot, and generator.
- **Disambiguation Rules**: Extend `multi_def_speech.rs` or `resolve_with_context` in `mod.rs` for finer-grained context handling.
- **Performance**: Swap the `HashMap` for `ahash` or `fxhash` for faster word lookups.
- **Serialization**: Add `serde` support to serialize the compiled lexicon and reduce startup time.
- **Test Coverage**: Add unit tests for edge cases in verb/noun suffix detection, pattern matching, and agreement checking.

Please open an issue or submit a pull request on Codeberg.

---

## License

This project is licensed under the **GNU General Public License v3.0** — see the [LICENSE](LICENSE) file for details.

You are free to use, modify, and distribute this software commercially, provided that derivative works are also licensed under GPLv3 and all source changes are disclosed.

---

## Acknowledgements

- Built with Rust and its amazing ecosystem.
- Inspired by traditional grammar checkers (e.g., LanguageTool) and modern NLP techniques.
- Audio effects powered by the `rodio` crate.
- Terminal effects powered by the `colored` and `messagio` crates.
- Voice output powered by `espeak`.

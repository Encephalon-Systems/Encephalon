# 📚 Lexicon Grammaticae

**A sophisticated, real-time English grammar validation shell with dynamic lexicon loading and audio-visual feedback.**

Lexicon Grammaticae is a Rust-based natural language processing (NLP) tool that validates English sentences against a comprehensive set of grammatical patterns. It features a dynamic lexicon that detects verb conjugations (`-ing`, `-ed`, `-s`) and noun plurals on the fly, a rich pattern-matching engine, an interactive grammar shell, and a grammar-aware chatbot — both with synchronized audio-visual feedback.

---

## ✨ Features

- **Dynamic Lexicon**: Automatically detects and tags verb forms (`running`, `walked`, `eats`) and noun plurals (`cats`, `children`) using suffix rules, reducing the need for static word lists.
- **Pattern-Based Grammar**: Validates sentences against a large set of grammatical patterns, including:
  - Copular, transitive, intransitive, and ditransitive structures.
  - Questions (WH-, Yes/No, Tag, Echo).
  - Negation, passive voice, progressive, and perfect tenses.
  - Conditionals, reported speech, possessives, and imperatives.
  - Medical domain-specific patterns.
- **Context-Aware Disambiguation**: Intelligently resolves words with multiple parts of speech (e.g., "run" as noun vs. verb) based on surrounding words (determiners, pronouns, etc.).
- **Live Pattern Count**: The pattern count is read at runtime — add new patterns to the library and every part of the program reflects the new total automatically, with no hardcoded numbers anywhere.
- **Interactive Shell** (`lexi`): A user-friendly CLI for testing sentences in real time with audio-visual pulse feedback.
- **Grammar-Aware Chatbot** (`chatbot`): A conversational assistant that validates your grammar as you chat, remembers your name and topics, tells jokes, and optionally speaks responses aloud via `espeak`.
- **Audio-Visual Feedback**: Synchronized visual pulses (green for valid, yellow for warnings, red for errors) and optional audio beeps.
- **Rich Command Set**: Commands for viewing the lexicon, grammar patterns, adjusting audio/speed, and getting spelling suggestions.

---

## 🚀 Getting Started

### Prerequisites

- **Rust**: Install via [rustup.rs](https://rustup.rs/) (MSRV: 2021 edition).
- **Audio (shell)**: The project uses `rodio` for audio. On Linux, you may need `alsa` or `pulseaudio` development libraries.
- **Voice (chatbot)**: Requires `espeak` for text-to-speech. Install with:

  ```bash
  sudo apt-get install espeak
  # Optional — better voice quality:
  sudo apt-get install espeak-mbrola mbrola-us1
  ```

### Installation

1. **Clone the repository:**
   ```bash
   git clone https://github.com/your-username/lexicon_grammaticae.git
   cd lexicon_grammaticae
   ```

2. **Build and run the grammar shell:**
   ```bash
   cargo run --bin lexi
   ```

3. **Build and run the chatbot:**
   ```bash
   cargo run --example chatbot
   ```

   The first build will compile all dependencies (this may take a few minutes). Subsequent runs will be instant.

---

## 🖥️ Grammar Shell Usage

Once the shell is running, type any English sentence and press `Enter` to see the validation result.

```text
╔══════════════════════════════════════════════════════════╗
║            GRAMMAR VALIDATION SHELL                      ║
║  Type a sentence. Get instant grammar feedback.          ║
║  :quit to exit  •  :help for commands                    ║
╚══════════════════════════════════════════════════════════╝

you > the cat is sleeping on the mat
  ✓ VALID
     the[Det]  cat[N.sg]  is[V.be]  sleeping[V.ing]  on[Prep]  the[Det]  mat[N.sg]
✓ Pattern matched: copula_det_adj_noun_sg_is_ing_noun, copula_noun_sg_is_ing_noun

you > She run quickly
  ⚠ WARN Unknown words detected
     She[Pro.subj]  run[?]  quickly[Adv]
⚠ Unknown words detected: run
⚠ Closest pattern: sv_sg3_verbsg — 'She' is Pro.subj but expected V.sg
  💡 Problem word: 'She'
     'She' is a subject pronoun (I/he/she), use object pronoun (me/him/her)
```

### Shell Commands

| Command | Description |
| :--- | :--- |
| `:help` | Show detailed help and command list. |
| `:list` | Display all words currently loaded in the lexicon. |
| `:stats` | Show comprehensive lexicon statistics (word counts by type). |
| `:patterns` | List all loaded grammatical patterns. |
| `:audio` | Open the audio settings menu (toggle on/off, adjust volume, test sounds). |
| `:speed` | Adjust the animation speed (pulse and spinner). |
| `:suggest <word>` | Get spelling suggestions for a word using Levenshtein distance. |
| `:clear` | Clear the in-memory word type cache. |
| `:quit` / `:exit` | Exit the grammar validation shell. |

---

## 🤖 Chatbot Usage

The chatbot (`examples/chatbot.rs`) is a grammar-aware conversational assistant named **Lexi**. It validates your grammar as you chat and reports the exact number of patterns it has loaded at startup — automatically updated whenever new patterns are added to the library.

```text
╔══════════════════════════════════════════════════════════════╗
║                    🤖 LEΧΙ CHATBOT 🤖                        ║
║         Grammar-Aware Conversational Assistant               ║
╠══════════════════════════════════════════════════════════════╣
║  • 634 grammar patterns loaded and ready                     ║
║  • Chat naturally — I understand real English grammar!       ║
║  • Validate possessives: 'John's car', 'dogs' park'          ║
║  • Ask me questions — I understand all question types!       ║
║  • Type :quit to exit, :help for commands                    ║
╚══════════════════════════════════════════════════════════════╝

🤖 Lexi: Hello! I'm Lexi, your grammar-aware chatbot! I have loaded
         634 grammar patterns covering possessives, questions,
         negations, and much more.
```

The pattern count shown in the banner and welcome message is read directly from the loaded lexicon at runtime — it is never hardcoded. Adding new patterns to the `patterns/` module and wiring them into `init_patterns()` is all that is needed for Lexi to report the updated total.

### Chatbot Commands

| Command | Description |
| :--- | :--- |
| `:help` | Show detailed help and command list. |
| `:memory` | Show conversation memory (name, mood, topics, interaction count, pattern count). |
| `:clear` | Clear conversation history (name is preserved). |
| `:patterns` | List all loaded grammar patterns. |
| `:count` | Display the exact number of grammar patterns loaded. |
| `:grammar` | Toggle inline grammar feedback on/off. |
| `:voice` | Toggle voice on/off (requires `espeak`). |
| `:voice on` / `:voice off` | Explicitly enable or disable voice. |
| `:rate <0.5–2.0>` | Set speaking speed (1.0 is normal). |
| `:pitch <0–99>` | Set voice pitch (65 is feminine, 40 is masculine). |
| `:quit` / `:exit` | Exit the chatbot. |

### Things to Try

- Possessives: `"John's car"`, `"the dogs' park"`, `"children's books"`
- Questions: `"Where is the station?"`, `"What are you doing?"`
- Feelings: `"I feel tired"`, `"I'm happy today"`
- Tell Lexi your name: `"My name is Alex"`
- Ask for a joke: `"Tell me a joke"`
- Grammar check: say `"check grammar"` before a sentence

---

## 🏗️ Project Architecture

```text
src/
├── lib.rs              # Library entry point
├── main.rs             # CLI shell, UI, and audio-visual logic
├── lexicon/            # Lexicon management
│   ├── mod.rs          # Lexicon struct, WordType enum, caching
│   ├── core.rs         # Core words (pronouns, auxiliaries, be-verbs)
│   ├── common.rs       # Common words (determiners, prepositions, conjunctions)
│   ├── multi_def_speech.rs # Words with multiple POS and disambiguation rules
│   ├── verbs/          # Verb subsystem (dynamic detection, irregulars, rules)
│   │   ├── mod.rs
│   │   ├── irregular.rs
│   │   ├── rules.rs
│   │   └── sublexicon.rs
│   ├── nouns/          # Noun subsystem (plurals, irregulars, sublexicons)
│   │   ├── mod.rs
│   │   ├── rules.rs
│   │   └── sublexicon/
│   │       ├── mod.rs
│   │       ├── abstract_.rs
│   │       ├── animals.rs
│   │       ├── body.rs
│   │       ├── food.rs
│   │       ├── health.rs
│   │       ├── nature.rs
│   │       ├── objects.rs
│   │       ├── people.rs
│   │       ├── places.rs
│   │       └── transport.rs
│   └── adverbs/        # Adverb subsystem (manner, time, place, degree, etc.)
│       ├── mod.rs
│       ├── manner.rs
│       ├── time.rs
│       ├── place.rs
│       ├── degree.rs
│       ├── frequency.rs
│       ├── connective.rs
│       └── affirmation.rs
├── patterns/           # Grammar pattern definitions
│   ├── mod.rs          # Pattern coordinator and display
│   ├── fragments.rs    # Noun phrase and fragment patterns
│   ├── copular.rs      # Subject + be + complement patterns
│   ├── negation.rs     # Negation patterns (not, n't contractions)
│   ├── questions.rs    # All question types (WH-, yes/no, tag, echo)
│   ├── progressive.rs  # Be + verb-ing patterns
│   ├── transitive.rs   # SVO and related patterns
│   ├── passive.rs      # Be + past participle patterns
│   ├── complex.rs      # Perfect tenses, conditionals, reported speech
│   ├── possessive.rs   # Apostrophe and of-possessives
│   ├── existential.rs  # "There is/are" patterns
│   ├── imperative.rs   # Command patterns
│   ├── comparative.rs  # Comparative and superlative patterns
│   └── medical.rs      # Medical domain patterns
├── utils/              # Utilities
│   ├── mod.rs          # Word splitting, contraction expansion, punctuation handling
│   └── colors.rs       # Colored output and blink effects
└── examples/
    └── chatbot.rs      # Grammar-aware conversational chatbot (Lexi)
```

### Key Components

- **`Lexicon`**: A `HashMap<String, Vec<WordType>>` mapping words to their possible parts of speech. Provides methods for dynamic type detection, caching, and pattern matching.
- **`WordType`**: An enum representing all grammatical categories (e.g., `NounSg`, `VerbPl`, `Auxiliary`, `Determiner`).
- **`Pattern`**: Defines a sequence of required/optional `WordType` slots with a priority for matching.
- **Dynamic Detection**: `verbs/rules.rs` and `nouns/rules.rs` use suffix stripping and rule-based heuristics to identify derived forms without explicit dictionary entries.
- **Disambiguation**: `multi_def_speech` provides context-sensitive type selection for ambiguous words (e.g., "record" as noun or verb).
- **`PATTERN_COUNT`**: A `OnceLock<usize>` set once at startup from the live lexicon. Every binary and response string reads from it — no count is ever hardcoded.

---

## 🧪 Examples

**Valid Sentences:**

- `"I am a doctor."`
- `"He is running quickly."`
- `"Where did you put the book?"`
- `"The car was repaired by a mechanic."`
- `"If it rains, we will stay home."`
- `"She has been working all day."`
- `"John's car is red."`
- `"The dogs are barking loudly."`
- `"Can you help me?"`
- `"There is a cat on the roof."`

**Invalid Sentences (with helpful error messages):**

- `"Me go store."` → *'Me' is an object pronoun, use subject pronoun 'I'.*
- `"She run fast."` → *'run' is plural form, but singular verb required (adds -s/-es).*
- `"He don't like it."` → *Subject-verb agreement error with negation.*
- `"The children is playing."` → *'is' is singular be form, but plural subject requires 'are'.*
- `"I have went home."` → *'went' is simple past, but past participle 'gone' required with 'have'.*

---

## ⚙️ Dependencies

| Crate | Purpose |
| :--- | :--- |
| [`colored`](https://crates.io/crates/colored) | Terminal text coloring for syntax highlighting and status indicators. |
| [`rodio`](https://crates.io/crates/rodio) | Audio playback for beep sounds on validation results. |
| [`once_cell`](https://crates.io/crates/once_cell) | Lazy static initialization for caches and constant data. |
| [`messagio`](https://codeberg.org/VulpesPhantasma/messagio) | Enhanced messaging and audio-visual effects (pulsing, spinners). |
| [`rand`](https://crates.io/crates/rand) | Random number generation used by the chatbot for varied responses. |
| `cfg-if` | Conditional compilation macros for cross-platform compatibility. |

---

## 🤝 Contributing

Contributions are welcome! Areas for improvement include:

- **New Patterns**: Expand the pattern library (e.g., cleft sentences, relative clauses, more complex conditionals). Any patterns registered in `init_patterns()` are picked up automatically by both the shell and the chatbot.
- **Performance**: Optimize `HashMap` lookups with `ahash` or `fxhash` for faster word lookups.
- **Serialization**: Add `serde` support to save and load the compiled lexicon, reducing startup time.
- **Unicode**: Extend word splitting and detection to handle non-ASCII characters and international text.
- **Test Coverage**: Add unit tests for edge cases in verb/noun suffix detection and pattern matching.
- **Spelling Suggestions**: Improve the Levenshtein distance algorithm with word frequency weighting.
- **Chatbot Intents**: Add new `Intent` variants and response pools to `examples/chatbot.rs` for richer conversation.

Please open an issue or submit a pull request on GitHub.

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0** — see the [LICENSE](LICENSE) file for details.

You are free to:

- Use this software commercially.
- Modify and distribute copies.
- Charge for the software.

Under the following conditions:

- Disclose source code of derivative works.
- License derivative works under the same GPLv3.
- State all changes made to the code.
- Include copyright and license notices.

---

## 🙏 Acknowledgements

- Built with Rust and its amazing ecosystem.
- Inspired by traditional grammar checkers (e.g., LanguageTool) and modern NLP techniques.
- Audio effects powered by the `rodio` crate.
- Terminal effects powered by the `colored` and `messagio` crates.
- Voice output powered by `espeak`.
- Thanks to all open-source contributors who make Rust libraries possible.
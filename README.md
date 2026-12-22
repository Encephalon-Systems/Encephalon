# Encephalon

**A modular, local-first language system built on deterministic software and small specialized models.**

Encephalon is the workspace that holds the grammar engine **Lexicon Grammaticae**, the conversational agent **Lexi** and its libraries, and the Prolog knowledge library **Lexicon Enkyklios**. Until December 2026 the whole workspace was called Lexicon Grammaticae. That name now belongs to the grammar engine alone.

## Lexicon Grammaticae

**A real-time English grammar engine and foundational language layer for Lexi.**

Lexicon Grammaticae is a Rust-based English grammar validation library and interactive shell. It uses a large hand-built grammatical pattern system, a dynamic lexicon, contextual word disambiguation, agreement checking, lexical semantics, and deterministic reasoning to analyze English without requiring a large language model.

It is designed to be a **language foundation rather than a chatbot**.

The conversational system built on top of it is **Lexi**. Lexi adds memory, concepts, reasoning, planning, knowledge retrieval, dialogue handling, and an interchangeable language model layer. Structured external knowledge is provided independently by **Lexicon Enkyklios**, a standalone knowledge library built around Scryer Prolog and dynamically loaded knowledge packs.

The architecture deliberately separates:

* **grammar** from conversation,
* **knowledge** from the agent,
* **reasoning** from language generation,
* **memory** from the language model,
* and **deterministic execution** from neural components.

This means Lexi does not need to make the language model responsible for everything.

---

## Terminal chat

Run `cargo run --release --locked -p lexi` from the repository root. Lexi uses the full screen when both input and output are terminals. Add `-- --plain` for the line interface. Pipes also select the line interface.

- In full-screen mode, use Up and Down to recall up to 500 recent inputs from this session. Closing the app discards recall history. Older versions may have left a plain-text `<profile>.history` file. Lexi leaves those files untouched and no longer reads them.
- Use Ctrl+L or `:clear` to clear the screen, draft and input history. This keeps the active conversation and profile. To clear conversation context as well, say “Clear this conversation”. Saved facts remain.
- Use `:save` to write the profile. Check the status and message for any failure. Lexi also attempts to save when you exit.

## Conversation and reasoning

Try these turns in order. Lexi should identify the missing premise, use the explanation to complete the chain, then flag the conflict about Ben.

```text
If Lina is ready and calm, then Maya is happy.
Jo is cheerful provided that Maya is happy.
Lina is ready.
Is Jo cheerful?
Lina is calm because Ben is safe.
Could you tell me whether Jo is cheerful?
Why?
Ben is not safe.
Is Jo cheerful?
```

A second example separates what Maya last saw from the current route. Lexi should report that Maya saw an open door and route you through the hall.

```text
New topic.
The kitchen connects to the hall. The hall connects to the garden.
Maya saw that the door between the kitchen and the garden was open.
The door between the kitchen and the garden is closed.
Does Maya think the door between the kitchen and the garden is open?
How do I get from the kitchen to the garden?
```

Room maps last until a topic reset or the end of the session. Object movements use the saved event history. Try “Maya put a key in the box.” followed by “She put another key in the bag.” and “Where is the key?” to see Lexi ask which one you mean.

Lexicon Dialogos tracks up to eight recent topics in a session. Try “What is a petal part of?”, “What does a barometer measure?”, “Back to the petal.” and “What is the role of it?” The noun and relation facts live in the Enkyklios Prolog packs. Rust handles question forms.

Lexicon Logos can combine stated conditions and explain the result. Try these turns in order.

```text
If Alice is ready and Beth is calm, then Carl is happy.
Alice is ready.
Is Carl happy?
Beth is calm.
Is Carl happy?
How do you know?
```

The first question lacks a premise. The second has both. Try “What if Beth is not calm?” to revisit the last conditional question under a temporary assumption. Ask “Is Carl happy?” again to return to the original facts. “Actually, Beth is not calm.” replaces the stated premise for the rest of the exercise. Without an explicit correction, opposite statements remain conflicting evidence.

A side question such as “By the way, what is 8 times 7?” preserves the current story or follow-up. “What were you asking me?” repeats a pending social or planning question. These exercises stay out of the saved profile. See the [evaluation guide](evaluation/README.md) for coverage and limits.

## Architecture

Lexicon Grammaticae is one layer of Encephalon:

```text
                         ┌──────────────────────┐
                         │        Lexi          │
                         │  Conversational      │
                         │       Agent          │
                         └──────────┬───────────┘
                                    │
             ┌──────────────────────┼──────────────────────┐
             │                      │                      │
             ▼                      ▼                      ▼
      ┌─────────────┐       ┌──────────────┐       ┌──────────────┐
      │   Memory    │       │   Reasoning  │       │   Planning   │
      │  Postcard   │       │ deterministic│       │ goals/steps  │
      └─────────────┘       └──────────────┘       └──────────────┘
             │                      │                      │
             └──────────────────────┼──────────────────────┘
                                    │
                     ┌──────────────┴──────────────┐
                     │                             │
                     ▼                             ▼
             ┌──────────────┐              ┌───────────────┐
             │   Enkyklios  │              │  Language     │
             │  Knowledge   │              │    Model      │
             │  Library     │              │  replaceable  │
             └──────┬───────┘              └───────────────┘
                    │
                    ▼
             ┌──────────────┐
             │ Scryer Prolog│
             │ facts/rules  │
             └──────────────┘

                         ▲
                         │
                 ┌───────┴────────┐
                 │ Lexicon        │
                 │ Grammaticae    │
                 │                │
                 │ Grammar engine │
                 └────────────────┘
```

The dependency direction is intentional:

```text
Lexi
 ├── Lexicon Grammaticae
 ├── Lexicon Semantica
 ├── Lexicon Logos
 ├── Lexicon Chronos
 └── Lexicon Enkyklios

Lexicon Grammaticae
 └── standalone

Lexicon Enkyklios
 └── standalone
```

**Lexicon Grammaticae does not depend on Lexi.**

**Lexicon Enkyklios does not depend on Lexi.**

Both can therefore be used independently.

---

## The Three Major Components

### Lexicon Grammaticae

The deterministic language layer.

It provides:

* lexical lookup,
* part-of-speech classification,
* contextual disambiguation,
* morphological detection,
* subject-verb agreement,
* grammatical pattern matching,
* sentence validation,
* lexical definitions,
* synonyms and antonyms,
* semantic relationships,
* arithmetic and calculus,
* sentence generation,
* and diagnostic tooling.

It does not need a neural language model to determine whether a sentence matches its grammatical system.

### Lexicon Enkyklios

The structured knowledge layer.

Enkyklios is a **separate library**, not a subsystem embedded directly into Lexi.

Knowledge can be organized into independently loadable **knowledge packs**:

```text
knowledge/
├── zoology/
│   ├── load.pl
│   ├── mammals/
│   │   ├── canidae.pl
│   │   ├── bovidae.pl
│   │   └── ...
│   └── ...
├── astronomy/
├── chemistry/
├── geography/
└── ...
```

Enkyklios uses Scryer Prolog to represent structured facts and rules.

Lexi can request a knowledge pack when it needs it rather than loading every available subject into memory at startup.

This makes specialization possible without forcing every Lexi installation to carry the same knowledge base.

For example, one installation could specialize heavily in zoology while another could load chemistry, engineering, or astronomy packs.

The important distinction is:

> **The language model does not have to contain every fact Lexi knows.**

Structured facts can be stored, queried, and reasoned over directly.

### Lexi

Lexi is the agent that combines the components.

It provides:

* conversation,
* persistent memory,
* concept relationships,
* reasoning,
* planning,
* knowledge retrieval,
* dialogue handling,
* response construction,
* and optional neural language processing.

The language model is therefore **one component of Lexi**, not the entire architecture.

A model can be replaced without redesigning the grammar engine, memory system, knowledge system, or reasoning system.

---

## Why This Architecture Exists

Traditional language-model systems often place language understanding, factual knowledge, reasoning, memory, and generation inside one learned model.

Lexi takes a different approach.

```text
                 Traditional approach

       ┌─────────────────────────────┐
       │          Large LM           │
       │                             │
       │ language + facts + memory   │
       │ reasoning + generation      │
       └─────────────────────────────┘


                 Lexi architecture

       ┌─────────────────────────────┐
       │             Lexi            │
       │                             │
       │  orchestration + reasoning  │
       └──────────────┬──────────────┘
                      │
       ┌──────────────┼───────────────┐
       ▼              ▼               ▼
   Grammar        Knowledge         Memory
   engine         library           store
       │              │               │
       ▼              ▼               ▼
   deterministic    Prolog         Postcard
                      │
                      ▼
                 knowledge packs

                      +
                 optional LM
```

The goal is not to eliminate neural language models.

The goal is to **reduce how much the language model must be responsible for**.

A smaller model can therefore participate in a system where deterministic components handle tasks they are better suited to handling.

---

## Workspace

See the [development roadmap](ROADMAP.md) for the full priority list.

The engines and the conversational application share one Cargo workspace.

| Crate | Responsibility |
| --- | --- |
| `lexicon_grammaticae` | Grammar, lexicon and taxonomy |
| `lexicon_semantica` | Shared transfer roles and changes in possession |
| `lexicon_logos` | Concept graph, inference, comparison proofs and planning |
| `lexicon_enkyklios` | Prolog knowledge packs |
| `lexicon_disciplina` | Conversational lessons, follow-up questions and reviewable Prolog proposals |
| `lexicon_dialogos` | Topic history and dialogue moves |
| `lexicon_chronos` | Dates, plans and reminders |
| `lexicon_cosmos` | Object locations, containment and supporting event references |
| `lexicon_memoria` | Indexed facts, confidence, replacement, conflict detection and forgetting |
| `lexi` | Conversation, English questions and replies, passage tracking and persistent memory |
| `lexi_test` | Experimental evaluation harness |

### Lexicon Disciplina and saved lessons

Teach a noun in one turn, then answer the follow-up questions. Try these lines in the CLI.

```text
A glim is a small fictional animal.
It eats berries.
I think it lives in forests.
Where does a glim live?
It lives in forests.
What have you learned about glims?
It eats moss.
Actually, it eats moss.
What changed?
What does a glim eat?
How do you know?
Propose Prolog for glim.
```

Disciplina recognizes simple singular definitions for unfamiliar animals, plants, tools, instruments and vehicles, including explicitly fictional examples. Use one English word for the noun. It can ask for a diet, habitat or purpose. For example, “It is used for sorting stones.” teaches a purpose. A different answer prompts a correction request. “I think” marks a relationship as tentative. Only confirmed relationships appear in the proposed Prolog text, which requires human review. Lexi never edits the shipped packs.

Memoria saves these lessons separately from the general concept graph and personal facts. It retains up to 256 nouns, each with the latest eight statements per field, including their source text, time and uncertainty. “How do you know?” recalls the source of the last field discussed. “What changed?” lists its retained values. This history covers lesson fields only. It is not a transcript.

* Use `:facts` to list saved lesson names. “Resume lesson” returns to the most recently updated lesson, including after a restart.
* “Forget the diet of a glim” deletes that field and all its revisions. Habitat and purpose work the same way.
* “Forget the lesson about a glim” removes the whole lesson. “Clear this conversation” leaves saved lessons available.
* Lessons stay in the local profile. Markdown fact exports omit them. Save with `:save` or exit normally.

### Reading dense passages and adding fractions

Paste a paragraph on one line, then ask a question. For passages of 384 to 16,384 bytes with multiple sentences and at least one sentence of 18 words or more, Lexi indexes the sentences by key terms. It can extract a single year or an explicit name from a matching sentence. When the evidence is weaker it may quote the closest sentence. A quote is a search result and can be incomplete. Ask “Why?” for the source or the matching rationale. This route trades the detailed event analysis of shorter stories for faster retrieval.

Try this word problem as a single turn.

```text
Nora used 1/3 of a roll of paper. Sam used 1/6 of a roll of paper. There are 90 meters in a roll of paper. How many meters of paper did they use in total?
Why?
```

Lexi should answer 45 and show the calculation. The fraction reader combines shares of the same measure, checks the requested unit and requires a whole-number result.

### Everyday tasks and material properties

Try these questions in order.

```text
What can I use to dry my hands?
Where might you find it?
Why can it absorb water?
Which object can conduct electricity? (A) a towel (B) a wire (C) a rubber band
Why?
Can it conduct heat?
```

Lexi uses the Enkyklios noun packs to connect an object to a typical material, a property of that material and a physical process. A towel may be cotton, for example, and water spreads through the gaps between cotton fibers. The suggested location is a common place to look. It gives no evidence about where you left a particular towel. Electrical and thermal conductivity have separate entries.

### Multiple-choice questions and follow-ups

Use consecutive uppercase labels in parentheses, starting with `(A)`. Lexi checks the options against supported Prolog relations, Logos categories, passage evidence or a calculation. It returns the text of a single matching option. Try these as separate turns.

```text
What is the capital of Nepal? (A) Berlin (B) Kathmandu (C) Oslo
Why?
Which continent is it in? (A) Asia (B) Europe
Which material is buoyant? (A) glass (B) cork
I have 4 bags with 6 apples in each bag. I sold 8 apples. I bought 3 apples. How many apples do I have? (A) 24 (B) 16 (C) 19
Why?
```

The last calculation starts with 24 apples, subtracts 8 and adds 3. Changes must use the same unit. Lexi declines unsupported choices and flags multiple matches. A unique match means the available evidence supports that option. Lexi may lack facts about the alternatives.

In a dense passage, a sentence such as “The museum was built in New York in 1950” supports “Where was the museum built?” followed by “When was it built?” This depends on an explicit place and year and a single matching statement.

### Lexicon Cosmos and Lexicon Memoria

Try these turns in order.

```text
Sarah put her keys inside her purse.
She took her purse to the library.
Where are her keys?
How do you know?
```

Cosmos follows “in” and “inside” links from the keys to the purse and then to the library. The explanation uses the events behind those links. A new placement replaces the old one. Moving a bag does not carry an object that was under it. Cosmos rebuilds the links from up to 32 retained events. The reader distinguishes “Sarah’s purse” from “Nina’s purse” using possessive descriptions. A question about “the purse” can prompt a choice. Try answering “Sarah’s” or “I meant Nina’s purse.” A side question introduced with “By the way” preserves that choice.

Try a hypothetical move in a fresh conversation.

```text
Maya put the coin inside the case.
Maya put the case in the bag.
Maya left the cap on the bag.
Maya carried the bag to the park.
How many objects are in the bag?
What is inside the bag?
Where would the coin be if I moved the bag to the library?
Why?
Where is the coin?
```

Cosmos counts two named objects inside the bag, the case and the coin. The cap sits on top. The hypothetical move applies to a temporary copy of the world, so the last answer still places the coin at the park. Counts use distinct descriptions in retained events. Two objects both called “the coin” still share one entry.


In simple placements, “her”, “his” and “their” refer to the actor. Use an explicit name when someone moves another person's belongings. For two belongings of the same kind, give them different descriptions. The movement reader recognizes colors and the ordinals “first” through “fourth” on items and containers. Try the following turns.

```text
Maya put her first key in her red bag.
Maya put her second key in her blue bag.
Maya carried her red bag to the school.
Maya took her blue bag to the library.
Where is Maya's key?
The second one.
```

Lexi asks which key you mean, then locates the second key in the blue bag at the library. An ordinal identifies a label supplied in the story. Lexi does not assign numbers automatically. Two objects with exactly the same owner and description still share an identifier. Older events that omitted an owner remain unqualified.

Memoria owns the semantic fact index and lesson notebook. Lexi saves these with the event history, conversation checkpoint and agenda in a single Postcard profile. The migration test loads a small synthetic profile written with commit `aefe48e`, adds events, and reopens it.

```sh
cargo test --locked -p lexicon_cosmos -p lexicon_memoria
cargo test --locked -p lexi --test cosmos --test memory
```

### Lexicon Semantica

[Semantica](crates/lexicon_semantica/src/lib.rs) represents a counted transfer as an actor, action, recipient, object, quantity, tense, voice and optional reason. Grammaticae supplies noun normalization. Lexi uses these roles for event recall and passage arithmetic. Try these turns in order.

```text
Sarah gave Tom three apples because he was hungry.
How many apples did Tom receive?
Why did Sarah give Tom apples?
How many apples does Tom have?
```

Tom received three. His total is unknown until the story supplies a starting count. In a separate word problem, try “Tom had 2 apples. Sarah had 10 apples. Three apples were given to Tom by Sarah. How many apples does Tom have?” The result is five. Ask “Why?” to see the arithmetic.

The first version handles past-tense *gave*, *lent* and *sent*, including “Sarah gave three apples to Tom” and “Tom was given three apples by Sarah.” Both participants need single capitalized names. The object needs one noun and a positive integer in digits or words through twenty. A loan changes possession, with no automatic return. Lexi uses its name dictionary as a heuristic for *he* and *she* in reasons. Unresolved pronouns stay in the frame when the names provide no clear distinction.

Saved events encode counts in the existing modifier list. Earlier records with missing counts cannot recover those values. Self-contained arithmetic problems stay separate from saved events. Run `cargo test --release --locked -p lexicon_semantica` and `cargo test --release --locked -p lexi --test semantica` to check both layers.

### Lexicon Logos

[Lexicon Logos](crates/lexicon_logos/) is a Rust library. Use it directly with
`cargo test --locked -p lexicon_logos`. It uses the Grammaticae taxonomy with
the interactive shell disabled. Lexi exposes the same types through its existing
`lexi::concepts`, `lexi::reasoning` and `lexi::planning` paths.

```rust
use lexicon_logos::{ConceptGraph, Reasoner};

let graph = ConceptGraph::new();
let answer = Reasoner::new(&graph).is_a("dog", "animal");
assert!(answer.is_yes());
println!("{}", answer.explain());
```

Applications can implement `KnowledgeSource` to supply structural edges and
answer whether they have information about a subject. Lexi implements this
interface on its existing memory store. Personal preferences and event
histories stay out of graph traversal. The save format is unchanged.

---

# Lexicon Grammaticae

## Features

### Large grammatical pattern system

Lexicon Grammaticae currently contains **127,000+ grammatical structures**.

Patterns cover areas including:

* declarative sentences,
* WH-questions,
* yes/no questions,
* tag questions,
* echo questions,
* alternative questions,
* negative questions,
* negation,
* passive voice,
* progressive constructions,
* perfect constructions,
* modal complements,
* infinitive constructions,
* conditional clauses,
* relative clauses,
* discourse markers,
* appended clauses,
* emphasis,
* inversion,
* subjunctive constructions,
* idioms,
* fixed expressions,
* phrasal verbs,
* collocations,
* and common n-gram sequences.

The pattern catalogue combines hand-authored constructions with systematic frame generation.

---

## Dynamic Lexicon

The lexicon does not require every inflected form to exist as an independent dictionary entry.

Verb morphology can identify forms such as:

```text
run
running
runs
walk
walked
walking
eats
```

Noun morphology similarly handles plural forms such as:

```text
cat → cats
dog → dogs
```

alongside irregular forms such as:

```text
child → children
person → people
```

This allows the lexical system to cover substantially more surface forms than a static list alone.

---

## Context-Aware Disambiguation

English words frequently have multiple grammatical roles.

For example:

```text
run
fast
light
that
good
```

may receive different interpretations depending on their context.

Lexicon Grammaticae therefore does not simply ask:

> "What parts of speech can this word be?"

It also asks:

> "Which interpretation fits the surrounding structure?"

The resolver uses contextual rules involving:

* subject position,
* auxiliary position,
* determiners,
* noun context,
* prepositions,
* infinitive `to`,
* adverbial position,
* adjective position,
* and other local grammatical relationships.

---

## Dictionary and Thesaurus

The lexical system also acts as a semantic resource.

The engine provides dictionary-style definitions, synonyms, antonyms, and related terms.

The authored thesaurus contains thousands of curated entries organized by lexical category and semantic domain.

Where an authored definition is unavailable, the system can synthesize a structural description from semantic relationships.

This allows words participating in the engine's reasoning system to remain explainable even when they do not have a manually authored gloss.

---

## Subject-Verb Agreement

Agreement checking is integrated into validation.

Examples include:

```text
She is happy.        ✓
They are happy.      ✓

She are happy.       ✗
They is happy.       ✗
```

The system also handles auxiliary constructions where the following verb must return to its base form:

```text
She does work.       ✓
She does works.      ✗
```

---

## Grammar Shell

The `lg` binary provides an interactive grammar-validation environment.

```text
you > She has already finished the work.

  ✓ VALID

  she[Pro.subj]
  has[V.sg]
  already[Adv]
  finished[V.past]
  the[Det]
  work[N.sg]

  ✓ Pattern matched:
    perfect_pronoun_verbsg_adv_pastpart_det_noun
```

Invalid constructions are reported with their diagnostic information:

```text
you > She is are happy.

  ✗ ERROR
    No pattern match

  she[Pro.subj]
  is[V.be]
  are[V.be]
  happy[Adj]
```

### Shell commands

| Command              | Description                   |
| :------------------- | :---------------------------- |
| `:help`              | Show command help.            |
| `:list`              | Display lexicon entries.      |
| `:stats`             | Display lexicon statistics.   |
| `:patterns`          | List loaded grammar patterns. |
| `:audio`             | Configure audio feedback.     |
| `:speed`             | Configure animation speed.    |
| `:suggest <word>`    | Get spelling suggestions.     |
| `:thesaurus <word>`  | Show lexical relationships.   |
| `:define <word>`     | Show definitions.             |
| `:syn <word>`        | Show synonyms.                |
| `:ant <word>`        | Show antonyms.                |
| `:calc <expression>` | Use the mathematics engine.   |
| `:clear`             | Clear the word-type cache.    |
| `:quit` / `:exit`    | Exit.                         |

---

# Mathematics

Lexicon Grammaticae also contains a self-contained mathematical expression engine.

It can parse, simplify, solve, differentiate, integrate, and evaluate mathematical expressions.

Examples:

```text
:calc 2*(3+4)
14

:calc x + 2x + 1
3*x + 1

:calc expand (x+1)^2
x^2 + 2*x + 1

:calc solve 2x + 3 = 7
x = 2

:calc d/dx x^2
2*x

:calc integrate x^2
x^3/3 + C

:calc lim x->0 sin(x)/x
1
```

The grammar system also recognizes mathematical statements expressed in natural language.

For example:

```text
two plus two equals four
```

and:

```text
2 + 2 = 4
```

can both be interpreted as arithmetic statements.

---

# Sentence Generation

Lexicon Grammaticae can generate sentences directly from its grammatical pattern system.

The rule-based generator:

1. selects a grammatical structure,
2. identifies its lexical slots,
3. selects compatible words,
4. applies agreement-aware decisions,
5. validates the resulting sentence.

This is fundamentally different from unconstrained text generation.

The generator can produce novel sentences while using the grammar engine itself as the authority for grammatical validity.

Example:

```text
The dog is sleeping quietly.

They were happy.

She walked to the store.

He wants to learn the truth.
```

The generated sentences are grammatical according to the engine's own rule system.

Semantic quality is a separate problem.

---

# Audio and Visual Feedback

The interactive tools can provide synchronized visual and audio feedback.

The general feedback states are:

```text
green   → valid
yellow  → warning
red     → error
```

Audio playback is optional.

The engine itself remains usable without the audio stack when built without the shell/front-end features.

---

# Lexi

Lexi is the conversational agent built on top of Lexicon Grammaticae.

The important architectural distinction is that Lexi is **not simply a language model wrapped in a terminal**.

Its components can include:

```text
User input
    │
    ▼
Lexicon Grammaticae
    │
    ├── lexical analysis
    ├── grammatical validation
    ├── POS resolution
    └── structural interpretation
    │
    ▼
Lexi
    │
    ├── conversation
    ├── memory
    ├── concepts
    ├── reasoning
    ├── planning
    ├── knowledge retrieval
    └── response construction
          │
          ├── deterministic response
          └── optional language model
```

This allows Lexi to answer some questions without invoking a neural model at all.

---

## Try a conversation without a language model

Run `cargo run --locked -p lexi --example dialogue_session` from the workspace
root. Enter one turn per line. The example uses the same `reply_with_mind`
function as the interactive shell. It starts with a fresh in-memory session
and does not load or save a memory file. End input with Ctrl+D on Unix.

```text
You: A gizmo is a dog.
Lexi: Noted: gizmo is a dog.
You: Is it an animal?
Lexi: Yes — gizmo is a dog, which is an animal.
You: Why?
Lexi: Because a gizmo is a dog, and a dog is an animal.
You: What is a gizmo?
Lexi: You told me that gizmo is a dog.
```

Try “What did I just ask?” and “Repeat that.” These review the last question
and answer without replacing them. For a different kind of follow-up, try
“A synonym for happy”, “And sad?” and “An antonym” in sequence.

After a yes/no reasoning answer, “Why?” or “How do you know?” asks for the
premises behind that answer. A new ordinary turn clears the previous explanation.
After “What is a dog?”, try “Tell me more” and “Anything else?” to explore
narrower and broader terms while keeping the original topic.

Try “What is a bat?”, “The animal”, then “No, I meant the other one.”
You can pick a meaning by label or number. “The other one” switches only
when there is a single alternative. For “spring”, choose the season, water
source or mechanical spring explicitly. The other supported noun choices
are bank, bark, crane and mouse. “Define light” demonstrates selection by
part of speech using the dictionary. Choices last for the current exchange
and are never saved as facts.

### A conversation across topics

Run a 23-turn conversation with the same `Context` and `Mind` throughout.

```sh
cargo run --locked -p lexi --example dialogue_session < crates/lexi/examples/story.txt
```

The [sample conversation](crates/lexi/examples/story.txt) starts with an
introduction and a preference. Alice gives Bob a book, the speaker corrects
its colour, and Bob passes it to Carol. Lexi can ask where an event happened,
take a short answer, and distinguish the two transfers when asked who
received the book. Ask “How do you know?” to review the event Lexi used.

### Picking up a conversation later

The Lexi CLI saves to `crates/lexi/memories/lexi_memory.postcard` relative
to the working directory on `:save`, normal exit or EOF. To keep conversations
separate, run the following command with a different file for each profile.
Use the same file again to continue.

```sh
cargo run --locked -p lexi --bin lexi -- crates/lexi/memories/sam.postcard
```

For example, say “I'm Sam.” and “I like reading.”, then type `quit`.
Restart with the same command and ask “Where did we leave off?” or type
`:resume`. Lexi asks “What do you like about reading?” again. Answer
“It lets me explore new places.” and later ask “Why do I like reading?”

The local, unencrypted file holds learned facts, up to 32 recent events,
an introduction, up to 16 interests with reasons, and supported unfinished
questions about interests, feelings, interviews, plans or events. Use
`:resume` before referring to an earlier event by pronoun. The CLI does
not archive a transcript, reading passages or dictionary choices. The
plain-text dialogue example starts fresh. Markdown export includes only facts.

Ask “What do you remember about me?” to review personal details.
“Forget about reading” removes related details. “Clear this conversation”
removes the conversation and events while keeping separately taught facts.
Use `:save` after changes to update the file immediately.

This build reads Postcard versions 1 through 5. It writes version 4 for profiles without lessons and version 5 when lessons are present. Older builds cannot open version 5. Keep a backup before teaching lessons if you plan to use an older build again.

Lexi recognises simple past-tense actions such as giving, sending, buying
and finding. It anchors today, yesterday, last night and named weekdays to
local dates. A weekday means its most recent occurrence, including today.
“First”, “last” and “next” use date order when every matching event has a
known day. Ties and undated stories use mention order. A reason can be given
in the same sentence or as a follow-up. Lexi asks when the cause is unknown.

- “Actually, it was blue” updates the event in focus.
- “Forget that event” removes just that event.
- “Clear this conversation” clears session history, including events and
  casual preferences. Facts in the separate long-term store remain available.

### Lexicon Chronos

Chronos handles calendar arithmetic and a local agenda. Try these turns
in the default CLI from the repository root.

```text
I'm taking my driving test on Thursday.
How many days until my driving test?
Move my driving test to tomorrow.
:plans
:save
```

Restart Lexi with the same memory file. Say “Hello” or use `:resume`
after the date has passed. Lexi can ask how the plan went once.
“Cancel my driving test” removes the local entry. “Clear this conversation”
also clears the agenda. There are no background notifications or external
calendar changes. On shared machines use separate memory files.

An unqualified weekday includes today. “Next Thursday” means the first
Thursday strictly after today. Dates use the machine's local calendar.
You can use YYYY-MM-DD or a duration like “in 3 days” or “in 2 weeks”.
You can also say “My lesson is in four days” and then “Move my lesson
one day earlier.” Relative changes use the scheduled date. Day and week
counts accept digits or number words from zero through fourteen.
The agenda holds up to 32 distinct titles. Reusing a title changes its date.

### Everyday situations and learning

- Try “What if I dropped a vase on concrete?”, “What if it landed on a
  pillow instead?” and “What if I hadn't dropped it?” The drop scenario
  stays in the session. Typical materials and surfaces come from the noun
  packs, and Logos treats consequences as possibilities.
- Try “I bought a flinder.” If Lexi asks about an unfamiliar noun, supply
  “It's a musical instrument.” and confirm or decline the definition.
  The purchase is an event separate from the proposed category.
- Try “I feel overwhelmed.” then “Just listen.” or “Give me advice.”

### Following a conversation

- Say “I enjoy rowing.” Then try “I meant drawing, not rowing.” and
  “What do I enjoy?” A correction replaces a matching interest.
- Say “Nia handed Eli a key.” Then “Eli returned it.” Ask “Who has the key?”
  Lexi tracks possession based on reported events. A return requires a
  matching recipient. “Lia put a hat on the table.” and “Lia placed it in
  the closet.” update the location of the same object.
- Give three consecutive statements, “All whales are mammals.”, “All
  mammals are animals.” and “Finn is a whale.” Ask “Is Finn an animal?”
  and “How do you know?” The premise history is local to this conversation
  and limited to 8 KiB. An unrelated ordinary statement starts a new topic.

Run `cargo test --locked -p lexi --test continuity` to check these examples
and related cases, including corrections that should leave memory alone.

### Pronouns and temporary stories

Try “Alice gave Beth a ball.” followed by “She put it in the box.”
Lexi asks which person you meant. Answer “Beth.” and ask “Where is the ball?”
For a return, the previous recipient can give the object back.

Start a temporary story with “Suppose”, “Imagine”, “Assume” or “For this story,”.
Try these turns in order.

1. “Mia put a key in the drawer.”
2. “Imagine Mia put a key in the box. She gave it to Ian.”
3. “Ian handed it to Zoe. Who has it now?”
4. “Who had it before that?” followed by “How do you know?”
5. “End story.” followed by “Where is it?” Lexi returns to the drawer.

A recognized opening starts a separate session for simple movements, transfers
and reasoning. Another recognized opening replaces the story. Try “Suppose
Pip is a bird.”, “All birds have feathers.” and “Does it have feathers?”
Say “End story” or “Back to reality” to resume ordinary chat. Unsupported
story turns stay out of saved memory. Quitting discards the story and
`:save` saves only your regular profile. CLI commands still operate on that
profile. “Clear this conversation” also clears your regular conversation.

“Where was it before that?” asks about the preceding recorded location.
Lexi uses dated events in chronological order when all matching events have
dates and otherwise uses the order you mentioned them. Asking about the
previous state keeps the latest event in focus for subsequent pronouns.

Run `cargo test --locked -p lexi --test dialogue_transfer -- --nocapture`.
Each row checks the final reply and the expected counts of saved facts and events.
The [development cases](crates/lexi/tests/transfer_dev.txt) and
[separate evaluation](crates/lexi/tests/transfer_eval.txt) each went from
1/12 at `4b59918` to 12/12 in the first run after implementation. Both are
now regression fixtures. The evaluation uses similar sentence patterns and
measures these particular skills. A separate test saves and reloads a profile
to check that an imagined move leaves the real location intact.

### Sermo

Lexi's conversational replies come from [Sermo](experiments/sermo/README.md),
a 41 MB language model that runs in plain Rust. The symbolic engines handle
memory, reasoning and factual answers. Sermo speaks only where the rules had
nothing to say or only a stock reply. It either picks one of the replies the
grammar engine writes, or writes its own words. Its own words must pass Lexi's
guards (no invented facts, names or feelings) and the grammar engine. Try
`:sermo I went kayaking with Ana.` to see every candidate and why it was kept
or refused.

Lexi tracks the latest subject you read about, studied or learned about
during a conversation. Try switching subjects and then returning to one.

```text
You   I read about volcanoes today.
Lexi  What did you read about volcanoes?
You   I've been studying ancient Egypt.
Lexi  What did you learn about ancient Egypt?
You   What did I read about?
Lexi  You mentioned reading about volcanoes.
You   Tell me more about them.
```

The engine keeps the original subject (up to seven words) and can use it
for a follow-up lookup. Whether Lexi can
explain a subject depends on its knowledge sources. The three recent
subjects are session context and clear with “Clear this conversation.”

### Measuring dialogue and passage reasoning

Run the [dialogue benchmark](crates/lexi/tests/dialogue_cases.tsv) from the repository root.

```sh
cargo test --locked -p lexi --test dialogue_benchmark -- --nocapture
```

Each tab-separated row starts with a category and an expected result,
followed by one or more turns. Each row starts with a fresh memory and
scores only the final reply, in lowercase. Use `=` for an exact reply,
`^` for a prefix, `&` for required fragments and `|` for alternatives.
A plain phrase matches anywhere. These are development regression checks.
They do not measure a school grade level or performance on unseen stories.

Try “All sparrows are birds. All birds have wings. Finn is a sparrow.”
Then ask “Does Finn have wings?” and “How do you know?” Lexi can follow
positive class links to a property or its negation, report evidence on
both sides of a conflict and leave unsupported conclusions open. The
rules apply within the passage. An observation about some members does
not establish a property of a particular member.

### Reading short passages

Enter a paragraph on one line in Lexi, then ask one question per turn.

```text
Mateo planned to walk to the library. He took the bus instead because his ankle hurt.
Where was Mateo going?
Did he walk?
Why did he take the bus?
How do you know?
```

The reader recognises five narrow formats. A named person can express a plan
and do something else “instead”. Alternatively, a sequence of supported
past-tense events can describe an object changing hands. Recognised passages
stay separate from saved events. A new topic ends the reading session.
Reasons introduced with “because” are explicit. A small set of rain-related
clues can support a tentative explanation.

For vocabulary clues, try “A glippet is a small wooden scoop. Mara used it
to move grain.” Ask “What does glippet mean here?”, “Why did Mara use the
glippet?” and “How do you know?” The reader recognises simple definitions,
comma-delimited explanations and uses of the form “Tom used a pelter to
measure rainfall.” A use alone supports a tentative answer about purpose.
These clues stay in the reading session and do not change the dictionary.

For location tracking, try “Nora picked up a key in the kitchen. She walked
to the hall. Nora gave the key to Omar. Omar went to the garden.” Ask
“Where is the key?”, “How do you know?” or “Where was the key before the
garden?” A person carries items until dropping them or handing them over.
Lexi assumes a handoff occurs at the giver’s location. Use single-word names,
explicit locations and one action per sentence. If two objects match a
question, identify one by its description, such as “the blue one”.

For comparisons, enter “Mae is taller than Ben. Zoe is shorter than Ben.
Leo is taller than Mae.” on one line. Ask “Is Leo taller than Zoe?” and
“How do you know?” to see the connecting sentences. Lexi handles height,
age, speed, weight, size and strength separately. Use single-word names
and one comparison per sentence. When the passage gives no unique answer
or contains a contradictory ordering, Lexi reports that limitation.

Run `cargo test -p lexi --test reading -- --nocapture` to see the question
score. These are original development examples scored by expected phrases.
They do not measure a school reading level or performance on unseen texts.

### Noun packs in conversation

Lexi uses Lexicon Enkyklios and embedded Scryer Prolog. English question
patterns, pronoun resolution and reply wording live in Rust. The noun entries
and their properties live in the Prolog packs under
`crates/lexicon_enkyklios/knowledge/`. Try these sequences in the same chat.

- “What is a bicycle?” → “How many wheels does it have?” → “What powers it?”
- “How many players are on a soccer team?” → “Where is it played?”
- “What is an apple?” → “Where does it grow?” → “What kind of fruit is it?”
- “What do lions eat?” → “Where do they live?” → “How do you know?”
- “What is the function of the heart?”
- “What is a ukulele?” → “What family does it belong to?”
- “What continent is Ghana in?” → “Where does a librarian work?”
- “What is a vase made of?” → “What property does ceramic have?”
- “What is Pluto?” → “How many moons does it have?” → “What are the moons of Mars?” → “What does Titan orbit?”

For dialogue, Enkyklios collects single-line binary noun facts from the
trusted packs and starts Scryer on the first matching lookup. Use a lowercase
atom for the noun and an atom or unsigned integer for the value. For example,
`wheel_count(bicycle, 2).` adds a property under an existing predicate.
This lookup skips rules and interactive pack commands. Reload by restarting
Lexi. Sports entries describe standard play and vehicles describe typical
configurations. The packs are small examples with limited coverage.

### Reasoning about a selected meaning

Lexi also distinguishes five readings of “can”. Try “Define can”, then
“Permission” or “The fourth one”. “What is a can?” selects the container
reading directly. To see the grammar behind an example, ask the following.

```text
What does can mean in "Can you can a can of peaches?"
```

The resolver identifies an auxiliary, a preservation verb and a noun in
order. Ability, permission and possibility share the same modal tag.
The speaker may need to clarify which one they intend. In “They can fish”,
Lexi defaults to the modal reading because “fish” can be a verb.

These seven words have 18 distinct concepts in
`crates/lexicon_logos/src/concepts/senses.rs`. Each connects to the same graph as
the rest of Lexi's vocabulary. A flying bat inherits properties from mammals.
A sports bat has a handle and belongs to the equipment branch.

Try these turns in one session.

```text
What is a bat?
The animal.
Is it warm-blooded?
Why?
Does it have wings?
The other one.
Does it have a handle?
Remember that it is varnished.
Is it varnished?
The other one.
Is it varnished?
```

The explicit memory command stores the property on “sports bat”. The last
question should return uncertainty for the animal. In the interactive shell,
use “Forget sports bat” to remove user facts about that concept. The built-in
relationships remain. Part-of-speech choices without a graph entry can
provide definitions only.

### Choosing a meaning from context

Try “We played baseball yesterday”, “What is a bat?”, “Why?” and “The
other one”. Lexi can explain the clue and switch meanings. A bare lookup
can use keywords from the preceding statement. A phrase such as “river
bank” supplies its own clues. For a quoted example, try “What does mouse
mean in ‘The mouse was warm-blooded’?” Lexi checks graph properties,
categories and parts as well as vocabulary hints.

For “can”, the sentence pattern can suggest a modal reading. Compare
“I can swim”, “Can I leave?” and “Accidents can happen” using the same
“What does can mean in …?” question. These are heuristics. When several
readings fit, Lexi asks for clarification.

### Inspecting clauses and semantic roles

In the model-free dialogue session, try the following turns.

```text
Analyze A mammal held a baseball bat.
What does bat mean in "A mammal held a baseball bat"?
Why?
Analyze A baseball bat was held by a mammal.
What does bat mean in "A mammal held a bat"?
```

In the active sentence, *mammal* is the subject and agent. In the passive
sentence, *bat* becomes the subject and remains the theme. In both sentences,
*baseball* modifies *bat*. Without that modifier, the identity of the holder
alone gives Lexi too little evidence to choose a meaning.

Rust callers can use `validator.validate(sentence).clauses(&lexicon)`.
Each index points into the normalized words and tags of the validation
result. The analysis covers simple clauses, including some coordinated
clauses, passive constructions and verbs with recipients. Role assignments
are heuristic. Complex embeddings and omitted subjects may be missed.

## Memory

Lexi maintains persistent memory separately from its language model.

Memory is intended to survive restarts and is represented independently from generated text.

The model therefore does not need to be retrained simply because Lexi learned something during a conversation.

---

## Concepts

Lexi maintains a concept-oriented representation of information.

Concepts allow the agent to relate entities and ideas rather than treating every interaction as an isolated text-generation problem.

This provides a foundation for:

* relationships,
* classifications,
* learned facts,
* navigation,
* and reasoning.

---

## Reasoning

Lexi's reasoning layer produces explicit derivations rather than treating every conclusion as unexplained model output.

A reasoning result can therefore carry:

```text
question
    ↓
facts
    ↓
rules
    ↓
intermediate conclusions
    ↓
final conclusion
```

The purpose is to make the agent's reasoning inspectable.

---

## Planning

Planning uses structured goals and steps rather than requiring a language model to implicitly remember an entire plan.

This allows Lexi to represent:

```text
Goal
 ├── Step 1
 ├── Step 2
 ├── Step 3
 └── Completion
```

Planning and reasoning can therefore operate independently of language generation.

---

# Lexicon Enkyklios

Lexicon Enkyklios is the structured knowledge system used by Lexi.

It is deliberately **standalone**.

```text
Lexicon Enkyklios
        │
        ├── knowledge packs
        │
        ├── Markdown documentation
        │
        └── Scryer Prolog
               │
               ├── facts
               └── rules
```

A knowledge pack can represent a specialized domain.

For example:

```text
zoology/
astronomy/
chemistry/
biology/
geography/
```

The system can discover and load Prolog knowledge dynamically.

Lexi can request the relevant knowledge instead of loading every domain at startup.

### Why knowledge packs?

A general-purpose installation does not necessarily need the same knowledge as a specialized installation.

A user interested primarily in zoology could load:

```text
zoology
```

while another installation could load:

```text
chemistry
astronomy
physics
```

without requiring the entire knowledge ecosystem to become part of the core executable.

### Prolog

Scryer Prolog provides the formal representation for structured knowledge.
[ada-prolog](https://github.com/Encephalon-Systems/ada-prolog), an ISO Prolog
interpreter and compiler in Ada and SPARK, is being built to load the same
packs and give the same answers as Scryer.

This gives Enkyklios a natural way to express relationships such as:

```prolog
mammal(gray_wolf).
family(gray_wolf, canidae).
diet(gray_wolf, carnivore).
```

The knowledge system can then query relationships directly rather than asking a language model to reconstruct them from learned statistical associations.

---

# Markdown and MDEB

Markdown is used throughout the broader Lexi ecosystem as a human-readable knowledge and documentation format.

Lexi's document-oriented ecosystem is designed around the idea that knowledge should remain:

* readable,
* editable,
* version-controllable,
* inspectable,
* and usable without a proprietary database format.

Markdown can provide explanations and human-facing documentation while Prolog provides structured facts and rules.

This separation allows the same knowledge to have both:

```text
human-readable explanation
+
machine-readable structure
```

---

# Language Models

Lexi is designed to work with language models without making a particular model the foundation of the entire system.

The language model is responsible primarily for language-oriented tasks such as:

* conversational generation,
* linguistic interpretation,
* paraphrasing,
* and other tasks where neural language modeling is useful.

The surrounding Rust architecture remains responsible for deterministic operations.

This makes the model layer replaceable.

A smaller model can therefore be used without requiring the entire architecture to be redesigned.

The project is currently exploring compact models suitable for local and edge deployment, including models in the Pythia and TinyLlama class, while retaining the longer-term goal of an original Lexi language model.

The architecture is intentionally compatible with that progression:

```text
small external LM
       ↓
Lexi architecture
       ↓
experimental Lexi model
       ↓
original Lexi language model
```

The rest of the system does not need to become dependent on the model's internal implementation.

---

# Optional Neural Components

Lexicon Grammaticae has experimented with small neural components that learn from the deterministic engine.

These experiments follow an important architectural rule:

> **Neural components observe and learn from the deterministic system; they do not replace or silently modify it.**

The purpose of these experiments is to determine where neural methods are useful while preserving the deterministic engine as an independent foundation.

Any neural component should remain:

* optional,
* replaceable,
* isolated,
* and incapable of silently changing the grammar engine's rules.

---

# Pattern Coverage

Patterns are organized into modules under:

```text
crates/lexicon-grammaticae/src/patterns/
```

Major areas include:

| Module                 | Coverage                                                  |
| :--------------------- | :-------------------------------------------------------- |
| `copular.rs`           | Subject + be + adjective/noun                             |
| `transitive.rs`        | SVO, ditransitive, prepositional verbs                    |
| `negation.rs`          | Core negation                                             |
| `progressive.rs`       | Progressive constructions                                 |
| `passive.rs`           | Passive constructions                                     |
| `questions/`           | WH-, yes/no, tag, echo, alternative and related questions |
| `conditional.rs`       | Conditional constructions                                 |
| `relative_clauses.rs`  | Relative clauses                                          |
| `appended_clauses.rs`  | Appended and rhetorical clauses                           |
| `discourse_markers.rs` | Discourse markers and inversion                           |
| `hedging.rs`           | Epistemic and evidential constructions                    |
| `emphasis.rs`          | Clefts, inversion and emphasis                            |
| `subjunctive.rs`       | Subjunctive constructions                                 |
| `idioms.rs`            | Idiomatic constructions                                   |
| `fixed_expressions.rs` | Fixed expressions                                         |
| `phrasal_verbs.rs`     | Phrasal verbs                                             |
| `collocations.rs`      | Common lexical combinations                               |
| `corpus_ngrams.rs`     | N-gram sequences                                          |

The catalogue is intentionally extensible.

Adding a grammatical construction should not require changing the architecture of Lexi itself.

---

# Engine Architecture

```text
crates/lexicon-grammaticae/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── validator.rs
│   ├── validator_cli.rs
│   │
│   ├── lexicon/
│   │   ├── mod.rs
│   │   ├── common.rs
│   │   ├── multi_def_speech.rs
│   │   ├── verbs/
│   │   ├── nouns/
│   │   ├── adjectives/
│   │   ├── adverbs/
│   │   ├── prepositions/
│   │   ├── numbers/
│   │   ├── thesaurus/
│   │   └── semantics/
│   │
│   ├── patterns/
│   │   └── ...
│   │
│   ├── decisions/
│   │   ├── verb_selector.rs
│   │   ├── subject_selector.rs
│   │   └── determiner_selector.rs
│   │
│   ├── ml/
│   │   └── ...
│   │
│   └── markdown/
│       └── ...
│
├── examples/
│   ├── generator.rs
│   ├── prose_scan.rs
│   ├── markdown.rs
│   ├── ml_grammar.rs
│   ├── textgen.rs
│   └── probe_*.rs
│
└── tests/
    └── quarantine.rs
```

---

# Lexi Architecture

```text
crates/lexi/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   │
│   ├── memory/
│   │   └── persistent memory
│   │
│   ├── concepts/
│   │   └── concept graph
│   │
│   ├── reasoning/
│   │   └── derivation-aware reasoning
│   │
│   ├── planning/
│   │   └── goal and step structures
│   │
│   ├── science/
│   │   └── scientific knowledge
│   │
│   ├── ethics/
│   │   └── conduct layer
│   │
│   ├── answer/
│   │   └── response and conversational logic
│   │
│   └── convo/
│       └── optional neural dialogue components
│
├── examples/
└── tests/
```

The exact internal layout may evolve, but the architectural boundary remains:

**Lexi is the agent. Lexicon Grammaticae is the language foundation. Enkyklios is the knowledge library.**

---

# Dependencies

The project intentionally keeps the deterministic engine substantially lighter than the complete agent.

Typical engine responsibilities include:

| Dependency  | Purpose                                 |
| :---------- | :-------------------------------------- |
| `once_cell` | Lazy/static data                        |
| `rand`      | Random generation                       |
| `chrono`    | Timestamps                              |
| `colored`   | Terminal presentation                   |
| `cfg-if`    | Conditional compilation                 |
| `burn`      | Optional experimental neural components |
| `postcard`  | Optional model serialization            |

Lexi adds dependencies for capabilities such as:

* terminal interaction,
* audio,
* persistent state,
* messaging,
* and optional neural inference.

Lexicon Enkyklios remains an independent library with its own dependency boundary.

---

# Building

## Prerequisites

* Rust 1.85 or newer
* Edition 2024
* ALSA development headers when building the audio-enabled front ends on Linux
* `espeak` for voice output when using the voice functionality

On Debian/Ubuntu:

```bash
sudo apt-get install libasound2-dev pkg-config
sudo apt-get install espeak
```

Optional higher-quality voice packages can be installed separately.

---

## Installation

Clone the repository and enter the workspace:

```bash
git clone <repository>
cd lexicon_grammaticae
```

Build the grammar engine:

```bash
make lg
```

Run Lexi:

```bash
make lexi
```

Run the test suite:

```bash
make test
```

Display available Make targets:

```bash
make help
```

Cargo aliases are also available where configured:

```bash
cargo lg
cargo lexi
cargo t
```

---

# Development

The project uses release builds for normal testing because the grammar engine loads a large lexicon and a very large pattern catalogue.

```bash
make test
```

is therefore preferred over an unqualified debug test run.

Useful targets include:

| Command            | Purpose                        |
| :----------------- | :----------------------------- |
| `make test`        | Full release test suite        |
| `make test-fast`   | Faster development test suite  |
| `make ratchet`     | Grammar invariants             |
| `make corpus`      | Corpus diagnostics             |
| `make probes`      | Diagnostic probes              |
| `make engine-only` | Build the engine independently |
| `make hooks`       | Install pre-commit gates       |
| `make docker`      | Build reproducible environment |
| `make docker-test` | Test in the container          |
| `make lint`        | Advisory linting               |
| `make fmt-check`   | Advisory formatting check      |

---

# Testing Philosophy

Lexicon Grammaticae treats grammar correctness as an engineering problem.

The project uses several kinds of tests.

### Generated-pattern invariant

Every registered grammatical pattern should have at least one validating instance.

This acts as a regression ratchet against false rejects.

### Negative corpus

Known-invalid sentences are used to detect false accepts.

The project distinguishes between:

```text
must reject
must accept
known over-accept
```

so known precision problems cannot silently become permanent behavior.

### Tagger tests

Changes to contextual word disambiguation should test the actual tags produced by the resolver.

A sentence can remain valid under two different interpretations, meaning that testing only:

```rust
assert!(validator.is_valid(sentence));
```

may fail to detect a broken tagger.

Tests should therefore verify the intermediate representation when the purpose of the test is tagging.

### Probe-driven development

When investigating a grammar problem, create a small diagnostic probe first.

A good probe isolates one variable and compares it against a control case.

Property-style probes are particularly useful for finding invariance violations.

---

# Design Principles

The project follows several principles.

## 1. Deterministic systems should remain deterministic

If a task can be handled reliably by a grammar rule, parser, calculator, lookup, or formal knowledge query, it should not require probabilistic generation.

## 2. Neural components should be replaceable

Lexi should not depend on the internal architecture of a particular language model.

A model can be changed without replacing the grammar engine, memory system, or knowledge system.

## 3. Knowledge should be inspectable

Facts should not have to exist only as latent neural weights.

Enkyklios provides explicit, human-editable structured knowledge.

## 4. Knowledge should be modular

A user should not have to load every subject into every installation.

Knowledge packs can be loaded on demand.

## 5. Memory should be independent of the model

Conversation history and learned information should not disappear merely because the language model changes.

## 6. Explainability matters

Whenever practical, Lexi should be able to show how it reached a conclusion.

## 7. The smallest adequate component should do the job

A deterministic lookup should not become an LM inference.

A Prolog query should not become a generated answer.

A grammar validation should not become a probability score.

A neural model should be used where neural modeling actually provides value.

---

# Current Scope

Lexicon Grammaticae is currently strongest as a **structured English grammar and lexical system**.

It is not intended to claim perfect coverage of English.

English contains enormous numbers of:

* idiomatic expressions,
* dialectal constructions,
* specialized terminology,
* discourse phenomena,
* semantic ambiguities,
* pragmatic interpretations,
* and unusual grammatical edge cases.

The pattern catalogue is therefore expected to grow.

The important property is that new behavior can be added without replacing the underlying architecture.

---

# Roadmap

The broader Lexi architecture is moving toward a layered local AI system:

```text
                    Lexi
                     │
        ┌────────────┼────────────┐
        │            │            │
     Grammar      Knowledge     Memory
        │            │            │
        ▼            ▼            ▼
   Lexicon       Enkyklios     Postcard
 Grammaticae        │
                    ▼
                 Prolog
        │
        └──────────────┐
                       ▼
                 Reasoning
                       │
                       ▼
                  Planning
                       │
                       ▼
                Response layer
                       │
                       ▼
                Optional LM
```

Future work includes:

* continued grammar coverage,
* expanded lexical semantics,
* additional Enkyklios knowledge packs,
* improved knowledge-pack discovery and loading,
* stronger reasoning and planning,
* improved memory,
* compact language-model integration,
* an original Lexi language model,
* ONNX-based inference,
* and efficient local/edge deployment.

The long-term goal is not simply to make a larger chatbot.

It is to build a **modular language-and-reasoning system in which a relatively small neural model is surrounded by deterministic software that gives it capabilities it would otherwise have to learn internally**.

---

# Contributing

Contributions are welcome.

Useful areas include:

* new grammatical patterns,
* better contextual disambiguation,
* lexical expansion,
* semantic relationships,
* grammar tests,
* generator improvements,
* performance improvements,
* reasoning components,
* Enkyklios knowledge packs,
* documentation,
* and platform support.

Before making a grammar change:

```bash
make hooks
```

Before pushing:

```bash
make test
```

When investigating a grammar failure, prefer a diagnostic probe over guessing.

---

# License

Encephalon is licensed under the **GNU General Public License v3.0**.

See `gnu_license.md` for the complete license text.

Derivative works must comply with the terms of GPLv3.

---

# Acknowledgements

Encephalon is built with Rust and the broader Rust ecosystem.

The project draws inspiration from traditional grammar checkers, computational linguistics, formal language systems, symbolic reasoning, and modern neural language modeling.

The architecture intentionally combines these approaches rather than treating them as mutually exclusive:

```text
symbolic language processing
          +
formal knowledge
          +
deterministic reasoning
          +
persistent memory
          +
neural language modeling
```

The result is intended to be a language system where each component has a defined responsibility and where no single component has to pretend to be the entire intelligence.

### Reviewing saved facts

Use `review memory` to check for opposing preferences, positive and negative category statements about the same subject and object, or competing names in an imported profile. Lexi shows one pair at a time. Reply immediately with `keep the first` or `keep the second` to remove the other assertion. `Keep both` or `cancel review` leaves both records intact and ends the review. An unrelated reply expires the choice. Run the review again to restart.

Use `consolidate memory` to merge exact duplicate facts and begin review. The strongest record survives, with the newest timestamp breaking confidence ties. Ordinary teaching already avoids exact duplicates. This check covers stored semantic facts. It does not merge lesson notebooks, personal events or indirect conclusions.

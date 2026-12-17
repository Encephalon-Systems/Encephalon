# Lexi development roadmap

The numbered order reflects the proposed development cycle. The first two work together.

1. **Lexicon Disciplina** — Learn unfamiliar nouns, definitions and relationships through dialogue. Ask about gaps, flag conflicts, reason from lessons and propose Prolog entries for review.
2. **Lexicon Memoria** — Preserve provenance and correction history, consolidate memories into summaries, resume unfinished discussions, consider confidence, support selective forgetting and separate personal, fictional and general knowledge.
3. **Lexicon Cosmos** — Distinguish identical objects automatically, track quantities and physical changes, navigate connected locations, model relationships and beliefs, and reason about hypothetical actions.
4. **Lexicon Enkyklios** — Add noun and relationship packs for materials, buildings, geography, ecology, occupations, household items, education, music, weather, anatomy, clothing and infrastructure. Keep question patterns in Rust.
5. **Independent evaluation** — Assess bAbI, SQuAD, CoQA, CommonsenseQA, GSM8K and OpenBookQA where licenses permit. Separate first-run results from regression scores.
6. **Lingua** — Improve question rewriting, natural explanations, interpretation ranking and intent recognition. Check responses against symbolic conclusions while keeping the model small.
7. **Efficiency** — Measure startup, memory, CPU use, response latency, model size and energy per conversation before optimizing.

**Grammaticae** supports all stages. Continue improving contextual word senses, nested clauses, informal English, spelling, idioms, active and passive transformations, and implied subjects.

## Progress on steps 3 and 4

- Cosmos counts named objects through nested containers and can explain a single hypothetical move without saving it. Automatic identity tracking for repeated descriptions, physical changes, navigation and beliefs remain open.
- Enkyklios now includes buildings, ecology, clothing and infrastructure alongside expansions to the other eight domains. Try “What room might you find in a museum?”, “What lives in a coral reef?”, “What does a scarf cover?” and “What is the purpose of an aqueduct?” The Rust dialogue tests in `crates/lexi/tests/world_packs.rs` exercise all twelve domains.

## Progress on steps 5 and 6

- The [external QA pilot](evaluation/README.md#external-qa-pilot) covers six datasets. Preserve its baseline separately from retests. Investigate long-passage timeouts before increasing sample sizes.
- Lingua ranks two possible verbs for a follow-up in one inference pass. The symbolic engine binds names and activities, resolves indirect questions across several activity facts, and supplies evidence. Broader intent ranking and explanations remain open.

## Progress on step 7

- Added a [Linux conversation benchmark](evaluation/README.md#conversation-efficiency) and measured on-demand Prolog relation loading. Completed plain and full-screen release measurements. The terminal waits for input while idle and wraps only enough recent entries to cover the viewport and scroll offset. Hardware energy readings remain open because this host lacks a readable package counter.

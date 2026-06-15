// src/textgen/corpus.rs - Training corpus of POS-tag skeletons.
//
// The skeletons are the engine's own knowledge of what a sentence looks like:
// every declarative grammar pattern is, structurally, a sequence of required
// part-of-speech slots. We read those sequences straight out of the catalogue,
// deduplicate them, and hand them to the model as token-id sequences. No
// external text is ever involved.

use std::collections::HashSet;

use lexicon_grammaticae::lexicon::PatternPurpose;
use lexicon_grammaticae::Lexicon;

use super::tag_id;

/// The required-slot POS sequence of every standalone declarative pattern, as
/// token-id sequences, deduplicated. Optional slots are dropped (a pattern still
/// matches without them) and composition sub-patterns are skipped (they are not
/// standalone sentences). Sequences shorter than two tags are uninteresting.
pub fn skeletons(lexicon: &Lexicon) -> Vec<Vec<usize>> {
    let mut seen: HashSet<Vec<usize>> = HashSet::new();
    let mut out: Vec<Vec<usize>> = Vec::new();

    for p in lexicon.patterns.iter() {
        if p.category.is_some() {
            continue; // composition sub-pattern, not a standalone sentence
        }
        if !matches!(p.purpose, PatternPurpose::Sentence) {
            continue; // generate plain declaratives, not questions/fragments/etc.
        }
        if p.slots.iter().any(|s| s.sub.is_some()) {
            continue; // composition-slot pattern: skeleton would be incomplete
        }
        let seq: Vec<usize> = p
            .slots
            .iter()
            .filter(|s| !s.optional)
            .map(|s| tag_id(&s.word_type))
            .collect();
        if seq.len() < 2 {
            continue;
        }
        if seen.insert(seq.clone()) {
            out.push(seq);
        }
    }
    out
}

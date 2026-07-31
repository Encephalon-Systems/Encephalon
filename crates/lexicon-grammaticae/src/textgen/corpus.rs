// src/textgen/corpus.rs - Training corpus of POS-tag skeletons.
//
// The skeletons are the engine's own knowledge of what a sentence looks like:
// every declarative grammar pattern is, structurally, a sequence of required
// part-of-speech slots. We read those sequences straight out of the catalogue,
// deduplicate them, and hand them to the model as token-id sequences.
//
// In addition to the catalogue, the model can learn from REAL prose:
// `skeletons_from_sentences` tags each sentence of an external corpus (e.g. the
// Markdown files read by `src/markdown/`) with the `Validator` and folds the
// structures the engine certifies grammatical into the same token-id form. The
// engine remains the only source of ground truth — we never trust raw prose, we
// only learn the shapes the Validator already accepts.

use std::collections::HashSet;

use lexicon_grammaticae::lexicon::PatternPurpose;
use lexicon_grammaticae::{Lexicon, Validator};

use super::tag_id;

/// Longest prose sentence (in whitespace tokens) worth learning a skeleton from.
/// Comfortably above the sampler's ceiling so nothing generatable is lost.
pub const MAX_SENTENCE_LEN: usize = 24;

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

/// Extract POS-tag skeletons from real prose, using the `Validator` as both the
/// tagger and the gatekeeper. Every sentence is tagged; only those the Validator
/// certifies grammatical contribute a skeleton, so the generator learns
/// real-world sentence shapes the engine actually accepts rather than the long,
/// name-heavy, multi-clause prose it would reject. Skeletons are deduplicated and
/// those shorter than two tags dropped, mirroring [`skeletons`].
///
/// This is the bridge that lets the skeleton model learn from a real corpus —
/// e.g. sentences pulled out of Markdown files by `src/markdown/` — alongside the
/// pattern-derived skeletons. Returns `(skeletons, n_valid, n_tagged)` so callers
/// can report how much of the corpus actually contributed.
pub fn skeletons_from_sentences<I, S>(
    validator: &Validator,
    sentences: I,
) -> (Vec<Vec<usize>>, usize, usize, usize)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut counts: HashSet<Vec<usize>> = HashSet::new();
    let mut input_seen: HashSet<String> = HashSet::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    let (mut n_valid, mut n_tagged) = (0usize, 0usize);

    for s in sentences {
        let s = s.as_ref();
        let len = s.split_whitespace().count();
        // Skip very long sentences. Two reasons, and the second is the one that
        // matters in practice: the sampler never emits more than ~14 tags, so a
        // 60-token skeleton can never be generated and only adds noise; and
        // `is_valid` on a long multi-clause sentence is where the recursive
        // clause checker is slowest, which made folding in a corpus take longer
        // than the entire training run that followed it.
        if len < 2 || len > MAX_SENTENCE_LEN || !input_seen.insert(s.to_string()) {
            continue;
        }
        let tags = validator.get_tags(s);
        if tags.is_empty() {
            continue;
        }
        n_tagged += 1;
        // Only learn structures the engine already deems grammatical.
        if !validator.is_valid(s) {
            continue;
        }
        n_valid += 1;
        let seq: Vec<usize> = tags.iter().map(tag_id).collect();
        if seq.len() < 2 {
            continue;
        }
        // Deduplicated. Weighting these by corpus frequency, and oversampling
        // them to ~half the training set, was tried and MEASURED WORSE: clause
        // rate 81% -> 62%, overall validated 64% -> 42%. Prose skeletons are
        // longer and more varied than the catalogue's, and a CONTEXT-order
        // n-gram cannot represent that structure — it just produces incoherent
        // fragments. See the note in mod.rs.
        if counts.insert(seq.clone()) {
            out.push(seq);
        }
    }
    (out, n_valid, n_tagged, counts.len())
}

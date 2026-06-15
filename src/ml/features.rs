// src/ml/features.rs - Encode a sentence as order-aware part-of-speech features.
//
// Grammaticality depends on word *order*, so a plain bag of POS tags is useless
// ("the dog barked" and "barked the dog" share the same bag). We therefore use
// POS-tag bigrams (counts of adjacent tag pairs) alongside unigram counts and a
// length feature. The raw 23-way WordType set is folded into a coarse POS set to
// keep the bigram matrix small and dense.

use lexicon_grammaticae::WordType;

/// Number of coarse POS classes.
pub const NUM_COARSE: usize = 14;
/// Sequences are padded with START/END pseudo-tokens so first/last position
/// matters in the bigram features. Token alphabet size = coarse classes + 2.
const NUM_TOKENS: usize = NUM_COARSE + 2;
const START: usize = NUM_COARSE;
const END: usize = NUM_COARSE + 1;

/// Total feature-vector length: unigram counts + bigram counts + length.
pub const FEATURE_DIM: usize = NUM_COARSE + NUM_TOKENS * NUM_TOKENS + 1;

/// Fold a fine-grained `WordType` into a coarse POS class index.
fn coarse(t: &WordType) -> usize {
    use WordType::*;
    match t {
        Determiner => 0,
        QuestionWord => 1,
        NounSg | NounPl => 2,
        VerbSg | VerbPl | VerbBase | VerbPast | VerbIng => 3,
        VerbBe => 4,
        PronounSubj | PronounObj | PronounSg3 => 5,
        Auxiliary => 6,
        Adjective => 7,
        Preposition => 8,
        Adverb => 9,
        Conjunction => 10,
        Number | Ordinal => 11,
        Interjection => 12,
        Apostrophe | Unknown => 13,
    }
}

/// Encode a tagged sentence into a fixed-length feature vector.
pub fn encode(tags: &[WordType]) -> Vec<f32> {
    let seq: Vec<usize> = tags.iter().map(coarse).collect();
    let mut v = vec![0.0f32; FEATURE_DIM];

    // Unigram counts (slots 0..NUM_COARSE).
    for &c in &seq {
        v[c] += 1.0;
    }

    // Bigram counts over the START-padded-END sequence (slots after unigrams).
    let bigram_base = NUM_COARSE;
    let mut prev = START;
    for &c in seq.iter().chain(std::iter::once(&END)) {
        v[bigram_base + prev * NUM_TOKENS + c] += 1.0;
        prev = c;
    }

    // Normalize the count features by sentence length so magnitude doesn't just
    // encode "longer sentence". Length itself goes in the final slot.
    let len = seq.len().max(1) as f32;
    for slot in v.iter_mut().take(FEATURE_DIM - 1) {
        *slot /= len;
    }
    v[FEATURE_DIM - 1] = (seq.len() as f32 / 10.0).min(3.0);

    v
}

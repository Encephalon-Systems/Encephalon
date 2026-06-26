// src/ml/features.rs - Encode a sentence as order-aware part-of-speech features.
//
// Grammaticality depends on word *order*, so a plain bag of POS tags is useless
// ("the dog barked" and "barked the dog" share the same bag). The encoding has
// four blocks:
//
//   1. Unigram counts          — coarse POS class frequencies.
//   2. Bigram counts           — adjacent coarse-tag pairs over a START/END-
//                                padded sequence (captures local order).
//   3. Length                  — a saturating sentence-length scalar.
//   4. First / last tag one-hot — explicit clause-boundary class.
//   5. Syntactic scalars       — hand-built high-signal cues computed from the
//                                *fine* tags (finite verb present, a subject
//                                precedes the verb, well-formed PPs / NPs,
//                                dangling boundaries, content density, ...).
//
// Blocks 4-5 give the small MLP linearly-accessible syntactic signal that is
// otherwise spread thinly across the bigram matrix.

use lexicon_grammaticae::WordType;

/// Number of coarse POS classes.
pub const NUM_COARSE: usize = 14;
/// Sequences are padded with START/END pseudo-tokens so first/last position
/// matters in the bigram features. Token alphabet size = coarse classes + 2.
const NUM_TOKENS: usize = NUM_COARSE + 2;
const START: usize = NUM_COARSE;
const END: usize = NUM_COARSE + 1;

// ---- block sizes / offsets ----
const UNI: usize = NUM_COARSE;
const BI: usize = NUM_TOKENS * NUM_TOKENS;
/// Number of hand-built syntactic scalar features (block 5).
const NUM_SCALAR: usize = 20;

const OFF_UNI: usize = 0;
const OFF_BI: usize = OFF_UNI + UNI;
const OFF_LEN: usize = OFF_BI + BI;
const OFF_FIRST: usize = OFF_LEN + 1;
const OFF_LAST: usize = OFF_FIRST + NUM_COARSE;
const OFF_SCALAR: usize = OFF_LAST + NUM_COARSE;

/// Total feature-vector length.
pub const FEATURE_DIM: usize = OFF_SCALAR + NUM_SCALAR;

/// Fold a fine-grained `WordType` into a coarse POS class index.
fn coarse(t: &WordType) -> usize {
    use WordType::*;
    match t {
        Determiner => 0,
        QuestionWord => 1,
        NounSg | NounPl | ProperNoun => 2,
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

// ---- fine-grained predicates for the syntactic scalar block ----
use WordType::*;

fn is_finite(t: &WordType) -> bool {
    matches!(t, VerbSg | VerbPl | VerbBe | VerbPast)
}
fn is_subject(t: &WordType) -> bool {
    matches!(t, NounSg | NounPl | ProperNoun | PronounSubj | PronounSg3)
}
fn is_noun(t: &WordType) -> bool {
    matches!(t, NounSg | NounPl | ProperNoun)
}
fn is_verb_any(t: &WordType) -> bool {
    matches!(t, VerbSg | VerbPl | VerbBase | VerbPast | VerbIng | VerbBe)
}
/// Something that can head/fill an NP slot after a preposition or determiner.
fn is_np_filler(t: &WordType) -> bool {
    matches!(t, NounSg | NounPl | ProperNoun | PronounObj | PronounSg3 | Adjective | Number | Ordinal | Determiner)
}

/// Encode a tagged sentence into a fixed-length feature vector.
pub fn encode(tags: &[WordType]) -> Vec<f32> {
    let seq: Vec<usize> = tags.iter().map(coarse).collect();
    let mut v = vec![0.0f32; FEATURE_DIM];
    let n = tags.len();
    let len = n.max(1) as f32;

    // Block 1: unigram counts.
    for &c in &seq {
        v[OFF_UNI + c] += 1.0;
    }

    // Block 2: bigram counts over the START-padded-END sequence.
    let mut prev = START;
    for &c in seq.iter().chain(std::iter::once(&END)) {
        v[OFF_BI + prev * NUM_TOKENS + c] += 1.0;
        prev = c;
    }

    // Normalize the count blocks (unigram + bigram) by length so magnitude isn't
    // just "longer sentence". Boundary/scalar blocks below are already bounded.
    for slot in v[OFF_UNI..OFF_LEN].iter_mut() {
        *slot /= len;
    }

    // Block 3: saturating length.
    v[OFF_LEN] = (n as f32 / 10.0).min(3.0);

    // Block 4: first / last coarse-tag one-hot.
    if let Some(first) = tags.first() {
        v[OFF_FIRST + coarse(first)] = 1.0;
    }
    if let Some(last) = tags.last() {
        v[OFF_LAST + coarse(last)] = 1.0;
    }

    // Block 5: hand-built syntactic scalars.
    write_scalars(tags, &mut v[OFF_SCALAR..OFF_SCALAR + NUM_SCALAR]);

    v
}

/// Fill the syntactic scalar block. Each feature is a 0/1 flag or a bounded
/// ratio; all are derived purely from the fine POS-tag sequence.
fn write_scalars(tags: &[WordType], out: &mut [f32]) {
    let n = tags.len();

    let first_subject = tags.iter().position(is_subject);
    let first_finite = tags.iter().position(is_finite);

    let count = |f: fn(&WordType) -> bool| tags.iter().filter(|t| f(t)).count();
    let n_det = count(|t| matches!(t, Determiner));
    let n_adj = count(|t| matches!(t, Adjective));
    let n_prep = count(|t| matches!(t, Preposition));
    let n_verb = count(is_verb_any);
    let n_noun = count(is_noun);
    let n_content = count(|t| is_noun(t) || is_verb_any(t)
        || matches!(t, Adjective | Adverb));

    // Adjacency tallies.
    let mut det_then_verb = 0usize; // "the runs" — agreement/structure breakage
    let mut det_then_noun = 0usize; // "the dog" — well-formed
    let mut adj_then_noun = 0usize; // "big dog" — well-formed
    let mut prep_then_np = 0usize;  // "in the" / "in dogs" — well-formed PP onset
    let mut repeated = 0usize;      // adjacent identical coarse class — often noise
    for w in tags.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if matches!(a, Determiner) && is_verb_any(b) { det_then_verb += 1; }
        if matches!(a, Determiner) && is_noun(b) { det_then_noun += 1; }
        if matches!(a, Adjective) && is_noun(b) { adj_then_noun += 1; }
        if matches!(a, Preposition) && is_np_filler(b) { prep_then_np += 1; }
        if coarse(a) == coarse(b) { repeated += 1; }
    }

    let ratio = |num: usize, den: usize| if den == 0 { 0.0 } else { num as f32 / den as f32 };
    let flag = |b: bool| if b { 1.0 } else { 0.0 };

    let f = [
        // presence / global structure
        flag(first_subject.is_some()),                                   // 0 has subject
        flag(first_finite.is_some()),                                    // 1 has finite verb
        flag(matches!((first_subject, first_finite), (Some(s), Some(v)) if s < v)), // 2 subject precedes verb
        flag(count(|t| matches!(t, Auxiliary)) > 0),                     // 3 has auxiliary
        flag(count(|t| matches!(t, VerbBe)) > 0),                        // 4 has copula/be
        // clause-boundary cues
        flag(tags.first().map_or(false, is_finite)),                     // 5 starts with finite verb
        flag(tags.first().map_or(false, is_subject)),                    // 6 starts with subject
        flag(tags.first().map_or(false, |t| matches!(t, Determiner))),   // 7 starts with determiner
        flag(tags.last().map_or(false, |t| matches!(t, Preposition))),   // 8 ends with preposition (dangling)
        flag(tags.last().map_or(false, |t| matches!(t, Determiner))),    // 9 ends with determiner (dangling)
        flag(tags.last().map_or(false, |t| matches!(t, Conjunction))),   // 10 ends with conjunction (dangling)
        flag(tags.last().map_or(false, is_noun)),                        // 11 ends with noun
        // well-formedness ratios
        ratio(det_then_noun, n_det),                                     // 12 det->noun rate
        ratio(adj_then_noun, n_adj),                                     // 13 adj->noun rate
        ratio(prep_then_np, n_prep),                                     // 14 prep->NP rate
        ratio(det_then_verb, n),                                         // 15 det->verb rate (bad)
        ratio(repeated, n),                                              // 16 adjacent-duplicate rate (bad)
        // density / counts
        ratio(n_verb, n),                                                // 17 verb density
        ratio(n_noun, n),                                                // 18 noun density
        ratio(n_content, n),                                             // 19 content-word density
    ];
    debug_assert_eq!(f.len(), out.len());
    for (slot, val) in out.iter_mut().zip(f.iter()) {
        *slot = *val;
    }
}

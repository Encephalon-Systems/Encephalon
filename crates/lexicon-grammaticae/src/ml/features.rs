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

/// Number of coarse POS classes. Nouns, finite verbs, and subject pronouns are
/// split by grammatical NUMBER — agreement ("the dogs runs") is the most common
/// natural negative in the training data, and with a single noun class and a
/// single verb class it was literally invisible to the model ("the dogs run"
/// and "the dogs runs" encoded identically).
pub const NUM_COARSE: usize = 17;
/// Sequences are padded with START/END pseudo-tokens so first/last position
/// matters in the bigram features. Token alphabet size = coarse classes + 2.
const NUM_TOKENS: usize = NUM_COARSE + 2;
const START: usize = NUM_COARSE;
const END: usize = NUM_COARSE + 1;

// ---- block sizes / offsets ----
const UNI: usize = NUM_COARSE;
const BI: usize = NUM_TOKENS * NUM_TOKENS;
/// Number of hand-built syntactic scalar features (block 5).
const NUM_SCALAR: usize = 26;

const OFF_UNI: usize = 0;
const OFF_BI: usize = OFF_UNI + UNI;
const OFF_LEN: usize = OFF_BI + BI;
const OFF_FIRST: usize = OFF_LEN + 1;
const OFF_LAST: usize = OFF_FIRST + NUM_COARSE;
const OFF_SCALAR: usize = OFF_LAST + NUM_COARSE;

/// Total feature-vector length.
pub const FEATURE_DIM: usize = OFF_SCALAR + NUM_SCALAR;

/// Fold a fine-grained `WordType` into a coarse POS class index. Number-bearing
/// classes stay split (see [`NUM_COARSE`]) so bigrams can carry agreement:
/// "NounPl→VerbSg" is its own transition, distinct from "NounPl→VerbPl".
/// (`VerbBe` cannot be split the same way — is/are share one tag, so be-form
/// agreement stays out of reach of a tags-only encoding.)
fn coarse(t: &WordType) -> usize {
    use WordType::*;
    match t {
        Determiner => 0,
        QuestionWord => 1,
        NounSg | ProperNoun => 2,
        NounPl => 3,
        VerbSg => 4,
        // VerbPl doubles as the base form; they fill the same surface slot.
        VerbPl | VerbBase => 5,
        // Number-neutral verb forms.
        VerbPast | VerbIng => 6,
        VerbBe => 7,
        // he/she/it — takes VerbSg; the other subject pronouns take VerbPl.
        PronounSg3 => 8,
        PronounSubj | PronounObj => 9,
        Auxiliary => 10,
        Adjective => 11,
        Preposition => 12,
        Adverb => 13,
        Conjunction => 14,
        Number | Ordinal => 15,
        Interjection | Apostrophe | Unknown => 16,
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
/// Grammatical number of a subject token, resolved from BOTH the tag and the
/// word: the resolver tags "he" and "they" alike as `PronounSubj`, so the tag
/// alone cannot distinguish "he runs" (fine) from "they runs" (clash) — only
/// the word can. Without this, those two sentences encode IDENTICALLY with
/// opposite labels and the model can never learn both.
/// `None` = no opinion (unknown pronoun, non-subject tag).
fn subject_number(t: &WordType, word: Option<&str>) -> Option<bool> {
    // true = singular (takes VerbSg), false = plural/base (takes VerbPl)
    match t {
        NounSg | ProperNoun | PronounSg3 => Some(true),
        NounPl => Some(false),
        PronounSubj => {
            let w = word?;
            if ["he", "she", "it"].iter().any(|p| w.eq_ignore_ascii_case(p)) {
                Some(true)
            } else if ["i", "you", "we", "they"].iter().any(|p| w.eq_ignore_ascii_case(p)) {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Judge subject-verb number agreement for the FIRST subject and the finite
/// verb that follows it (skipping adverbs). `None` when there is no such pair,
/// the subject's number is unknown, or the verb form is number-neutral
/// (past/participle/be) or governed by an auxiliary ("the dog can run" — base
/// form is required there, not a clash).
fn agreement(tags: &[WordType], words: &[&str]) -> Option<bool> {
    let subj = tags.iter().position(is_subject)?;
    let mut i = subj + 1;
    while i < tags.len() && matches!(tags[i], Adverb) {
        i += 1;
    }
    let number = subject_number(&tags[subj], words.get(subj).copied())?;
    match tags.get(i)? {
        VerbSg => Some(number),
        VerbPl => Some(!number),
        _ => None,
    }
}

/// Encode a tagged sentence into a fixed-length feature vector. `words` must
/// be the tokens the tags were resolved from; when the two lengths disagree
/// (e.g. a tokenizer split the caller didn't mirror), the word-aware
/// refinements quietly degrade to tag-only behavior.
pub fn encode(tags: &[WordType], words: &[&str]) -> Vec<f32> {
    let words: &[&str] = if words.len() == tags.len() { words } else { &[] };
    let word_at = |i: usize| words.get(i).copied();
    // Word-conditional coarse class: a `PronounSubj` that is lexically 3rd-
    // person singular ("he/she/it") belongs in the PronounSg3 class, so the
    // bigram block can tell "he runs" from "they runs".
    let seq: Vec<usize> = tags
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if matches!(t, PronounSubj) && subject_number(t, word_at(i)) == Some(true) {
                coarse(&PronounSg3)
            } else {
                coarse(t)
            }
        })
        .collect();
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

    // Block 4: first / last coarse-class one-hot (word-aware, same as block 2).
    if let Some(&first) = seq.first() {
        v[OFF_FIRST + first] = 1.0;
    }
    if let Some(&last) = seq.last() {
        v[OFF_LAST + last] = 1.0;
    }

    // Block 5: hand-built syntactic scalars.
    write_scalars(tags, words, &mut v[OFF_SCALAR..OFF_SCALAR + NUM_SCALAR]);

    v
}

/// Fill the syntactic scalar block. Each feature is a 0/1 flag or a bounded
/// ratio, derived from the fine POS-tag sequence plus the words where number
/// is lexical (subject pronouns) or repetition matters ("the the").
fn write_scalars(tags: &[WordType], words: &[&str], out: &mut [f32]) {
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
    let mut pl_then_sg = 0usize;    // "dogs runs" / "they runs" — number clash
    let mut sg_then_pl = 0usize;    // "dog run" / "he run" — number clash
    let mut det_then_det = 0usize;  // "the the" — doubled determiner
    let mut same_word = 0usize;     // adjacent identical WORD — near-always noise
    for (i, w) in tags.windows(2).enumerate() {
        let (a, b) = (&w[0], &w[1]);
        if matches!(a, Determiner) && is_verb_any(b) { det_then_verb += 1; }
        if matches!(a, Determiner) && is_noun(b) { det_then_noun += 1; }
        if matches!(a, Adjective) && is_noun(b) { adj_then_noun += 1; }
        if matches!(a, Preposition) && is_np_filler(b) { prep_then_np += 1; }
        if coarse(a) == coarse(b) { repeated += 1; }
        if matches!(a, Determiner) && matches!(b, Determiner) { det_then_det += 1; }
        match subject_number(a, words.get(i).copied()) {
            Some(false) if matches!(b, VerbSg) => pl_then_sg += 1,
            Some(true) if matches!(b, VerbPl) => sg_then_pl += 1,
            _ => {}
        }
        if let (Some(wa), Some(wb)) = (words.get(i), words.get(i + 1)) {
            if wa.eq_ignore_ascii_case(wb) {
                same_word += 1;
            }
        }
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
        // subject-verb number agreement (fine tags + pronoun words)
        flag(agreement(tags, words) == Some(false)),                     // 20 subject-verb mismatch
        flag(agreement(tags, words) == Some(true)),                      // 21 subject-verb match
        ratio(pl_then_sg, n),                                            // 22 plural-subject->sg-verb rate (bad)
        ratio(sg_then_pl, n),                                            // 23 singular-subject->pl-verb rate (bad)
        // word-level noise cues
        ratio(det_then_det, n),                                          // 24 doubled determiner rate (bad)
        ratio(same_word, n),                                             // 25 adjacent same-word rate (bad)
    ];
    debug_assert_eq!(f.len(), out.len());
    for (slot, val) in out.iter_mut().zip(f.iter()) {
        *slot = *val;
    }
}

// src/convo/features.rs - Encode a conversational utterance into a fixed vector.
//
// Dialogue acts are driven by *lexical cues* far more than grammaticality is:
// "hello", "thanks", "who", "yes" all but determine the act regardless of
// structure. So unlike src/ml/features.rs (pure POS), this encoder leads with
// the words themselves, hashed into buckets so the model can LEARN which cues
// map to which act without us hard-coding any of them. Five blocks:
//
//   1. Hashed word bag       — every token hashed into BAG buckets (length-
//                              normalised). Captures lexical content.
//   2. First-word hash       — the opening token hashed into FW buckets, as a
//                              one-hot. The first word usually fixes the act
//                              (wh-word -> question, "hello" -> greeting, ...).
//   3. Coarse POS unigrams   — normalised counts over 14 coarse POS classes,
//                              giving structural signal from the engine tagger.
//   4. Question structure    — does a finite verb / auxiliary front the clause?
//   5. Lexical scalars       — short bounded cues (length, single-word, first/
//                              second person, wh-onset, ends-with-question-mark).
//
// `encode` takes the raw token strings AND their POS tags (from the Validator),
// so callers pass both. Tokens are lowercased here defensively.

use lexicon_grammaticae::WordType;

/// Hashed word-bag width.
pub const BAG: usize = 256;
/// First-word hash width.
pub const FW: usize = 64;
/// Coarse POS classes (same folding as the grammaticality model).
pub const NUM_COARSE: usize = 14;
/// Hand-built scalar cues.
const NUM_SCALAR: usize = 9;

const OFF_BAG: usize = 0;
const OFF_FW: usize = OFF_BAG + BAG;
const OFF_COARSE: usize = OFF_FW + FW;
const OFF_SCALAR: usize = OFF_COARSE + NUM_COARSE;

/// Total feature-vector length.
pub const FEATURE_DIM: usize = OFF_SCALAR + NUM_SCALAR;

/// Deterministic FNV-1a hash so bucket assignment is stable across runs/builds.
fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn bucket(word: &str, width: usize) -> usize {
    (fnv1a(word) % width as u64) as usize
}

/// Fold a fine-grained `WordType` into a coarse POS class index (0..NUM_COARSE).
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

/// True for a tag that can finite-head a clause (interrogative onset cue).
fn fronts_question(t: &WordType) -> bool {
    use WordType::*;
    matches!(t, Auxiliary | VerbBe | QuestionWord)
}

const FIRST_PERSON: &[&str] = &["i", "me", "my", "mine", "myself", "i'm", "im"];
const SECOND_PERSON: &[&str] = &["you", "your", "yours", "yourself", "you're", "youre", "u"];
const WH_ONSET: &[&str] = &["what", "who", "where", "when", "why", "which", "whose", "whom", "how"];

/// Encode an utterance (raw tokens + their POS tags) into the feature vector.
/// `tags` may be shorter/empty if the tagger dropped tokens; blocks degrade
/// gracefully (the lexical blocks rely only on `tokens`).
pub fn encode(tokens: &[String], tags: &[WordType]) -> Vec<f32> {
    let mut v = vec![0.0f32; FEATURE_DIM];
    let lower: Vec<String> = tokens.iter().map(|w| w.to_lowercase()).collect();
    let n = lower.len();
    let len = n.max(1) as f32;

    // Block 1: hashed word bag, length-normalised.
    for w in &lower {
        let clean = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        if clean.is_empty() {
            continue;
        }
        v[OFF_BAG + bucket(clean, BAG)] += 1.0 / len;
    }

    // Block 2: first-word hash, one-hot.
    if let Some(first) = lower.first() {
        let clean = first.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        if !clean.is_empty() {
            v[OFF_FW + bucket(clean, FW)] = 1.0;
        }
    }

    // Block 3: coarse POS unigram counts, length-normalised.
    for t in tags {
        v[OFF_COARSE + coarse(t)] += 1.0 / len;
    }

    // Block 4 (folded into the scalar block below for compactness): see scalar 4.

    // Block 5: lexical/structural scalars.
    let has = |set: &[&str]| lower.iter().any(|w| set.contains(&w.as_str()));
    let ends_question = tokens
        .last()
        .map_or(false, |w| w.trim().ends_with('?'));
    let flag = |b: bool| if b { 1.0 } else { 0.0 };

    let s = &mut v[OFF_SCALAR..OFF_SCALAR + NUM_SCALAR];
    s[0] = (n as f32 / 6.0).min(2.0); // saturating length
    s[1] = flag(n == 1); // single-word move (yes / no / hello)
    s[2] = flag(n <= 3); // short move
    s[3] = flag(has(FIRST_PERSON));
    s[4] = flag(has(SECOND_PERSON));
    s[5] = flag(lower.first().map_or(false, |w| WH_ONSET.contains(&w.as_str()))); // wh-onset
    s[6] = flag(has(WH_ONSET)); // wh-word anywhere
    s[7] = flag(ends_question);
    s[8] = flag(tags.first().map_or(false, fronts_question)); // interrogative onset by POS

    v
}

// lexicon/adverbs/mod.rs - Adverb module

pub mod category;
mod manner;
mod time;
mod place;
mod degree;
mod frequency;
mod connective;
mod affirmation;
mod classes;

use super::{Lexicon, WordType};

/// Register the adverb-classified bulk vocabulary (unambiguously adverb-forming
/// endings like -ically/-ably/-ously). See `crate::lexicon::bulk_vocab`.
fn load_bulk(lexicon: &mut Lexicon) -> usize {
    use crate::lexicon::bulk_vocab::{self, BulkPos};
    let mut n = 0;
    for &w in bulk_vocab::WORDS {
        if bulk_vocab::classify(w) == BulkPos::Adverb {
            lexicon.add_word(w, WordType::Adverb);
            n += 1;
        }
    }
    n
}

pub fn load_adverbs(lexicon: &mut Lexicon) {
    println!("   Loading adverbs...");
    
    let manner_count = manner::load(lexicon);
    let time_count = time::load(lexicon);
    let place_count = place::load(lexicon);
    let degree_count = degree::load(lexicon);
    let frequency_count = frequency::load(lexicon);
    let connective_count = connective::load(lexicon);
    let affirmation_count = affirmation::load(lexicon);
    // Cross-cutting: re-tags words the other files already registered.
    let viewpoint_count = classes::viewpoint::load();
    
    let bulk_count = load_bulk(lexicon);

    let total = manner_count + time_count + place_count + degree_count +
                frequency_count + connective_count + affirmation_count + bulk_count;
    let _ = viewpoint_count;

    println!("   ✓ Loaded {} adverbs (manner: {}, time: {}, place: {}, degree: {}, frequency: {}, connective: {}, affirmation: {}, bulk: {})",
             total, manner_count, time_count, place_count, degree_count,
             frequency_count, connective_count, affirmation_count, bulk_count);
}
/// Dynamic -ly adverb detection: an UNREGISTERED word ending in "-ly" whose
/// stem is a registered adjective is that adjective's manner adverb —
/// "beautifully", "furiously", "silently". The sibling of
/// `adjectives::detect_adjective_inflection`; before it existed every -ly form
/// a sublexicon had not listed by hand was Unknown, so "Colorless green ideas
/// sleep furiously." and "She sang beautifully." were warnings about an
/// unfamiliar word while "He ran quickly." was not.
///
/// Only the stem is consulted, and only when the lexicon knows nothing about
/// the word itself (the caller checks registration first), so "family",
/// "only", "early" or "lovely" are never asked. The regular spelling changes
/// are restored: happ-ILY -> happy, gent-LE -> gently, bas-ICALLY -> basic,
/// ful-LY -> full.
pub fn detect_ly_adverb(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let stem = word.strip_suffix("ly")?;
    if stem.len() < 3 {
        return None;
    }
    let mut candidates = vec![stem.to_string()];
    if let Some(pre) = stem.strip_suffix('i') {
        candidates.push(format!("{pre}y")); // happily -> happy
    }
    if let Some(pre) = word.strip_suffix("ally") {
        candidates.push(pre.to_string()); // basically -> basic
    }
    if word.ends_with("bly") || word.ends_with("ply") || word.ends_with("tly") || word.ends_with("dly") {
        candidates.push(format!("{}le", &word[..word.len() - 1].trim_end_matches('l'))); // gently -> gentle
    }
    if stem.ends_with('l') {
        candidates.push(format!("{stem}l")); // fully -> full
    }
    candidates
        .iter()
        .any(|c| lexicon.has_type(c, &WordType::Adjective))
        .then_some(WordType::Adverb)
}

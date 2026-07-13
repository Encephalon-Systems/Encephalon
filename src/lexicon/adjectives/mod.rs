// lexicon/adjectives/mod.rs - Adjective module

mod quality;
mod color;
mod size;
mod age;
mod shape;
mod origin;
mod material;
mod personality;
mod emotion;
mod condition;
mod quantity;
mod time;
mod sensory;
mod value;
mod relational;
mod literary;

use super::{Lexicon, WordType};

pub fn load_adjectives(lexicon: &mut Lexicon) {
    println!("   Loading adjectives...");
    
    let mut total = 0;
    
    total += quality::load(lexicon);
    total += color::load(lexicon);
    total += size::load(lexicon);
    total += age::load(lexicon);
    total += shape::load(lexicon);
    total += origin::load(lexicon);
    total += material::load(lexicon);
    total += personality::load(lexicon);
    total += emotion::load(lexicon);
    total += condition::load(lexicon);
    total += quantity::load(lexicon);
    total += time::load(lexicon);
    total += sensory::load(lexicon);
    total += value::load(lexicon);
    total += relational::load(lexicon);
    total += literary::load(lexicon);
    total += load_bulk(lexicon);

    println!("   ✓ Loaded {} adjectives", total);
}

/// Dynamic -er/-est inflection detection: an unregistered word like "fastest"
/// or "greener" tags as Adjective when stripping the suffix — with
/// e-restoration ("largest" → "large"), consonant de-doubling ("biggest" →
/// "big"), or y-restoration ("happiest" → "happy") — yields a registered
/// adjective. Mirrors `detect_noun_form`/`detect_verb_form` for inflections
/// the sublexicons only list in base form.
pub fn detect_adjective_inflection(lexicon: &Lexicon, word: &str) -> Option<WordType> {
    let lower = word.to_lowercase();
    let base = lower
        .strip_suffix("est")
        .or_else(|| lower.strip_suffix("er"))?;
    if base.len() < 2 {
        return None;
    }

    let mut candidates = vec![base.to_string(), format!("{base}e")];
    let b = base.as_bytes();
    if base.len() >= 3 && b[base.len() - 1] == b[base.len() - 2] {
        candidates.push(base[..base.len() - 1].to_string());
    }
    if let Some(pre) = base.strip_suffix('i') {
        candidates.push(format!("{pre}y"));
    }

    candidates
        .iter()
        .any(|c| lexicon.has_type(c, &WordType::Adjective))
        .then_some(WordType::Adjective)
}

/// Register the adjective-classified bulk vocabulary (suffixes like -ous/-ive/
/// -able). See `crate::lexicon::bulk_vocab`.
fn load_bulk(lexicon: &mut Lexicon) -> usize {
    use crate::lexicon::bulk_vocab::{self, BulkPos};
    let mut n = 0;
    for &w in bulk_vocab::WORDS {
        if bulk_vocab::classify(w) == BulkPos::Adjective {
            lexicon.add_word(w, WordType::Adjective);
            n += 1;
        }
    }
    n
}
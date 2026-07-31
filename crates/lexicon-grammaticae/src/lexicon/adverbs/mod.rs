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
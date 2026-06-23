// lexicon/nouns/sublexicon/bulk.rs - Register the bulk-imported vocabulary.
//
// Every headword in `crate::lexicon::bulk_vocab::WORDS` is registered as a
// singular noun and tagged inanimate. The words are the single source of truth
// shared with the thesaurus mirror (thesaurus/nouns/bulk.rs).

use super::super::super::{Lexicon, WordType};

pub fn load(lexicon: &mut Lexicon) {
    for &w in crate::lexicon::bulk_vocab::WORDS {
        lexicon.add_word(w, WordType::NounSg);
        super::super::animacy::tag(w, super::super::animacy::Animacy::Inanimate);
    }
    println!("   ✓ Bulk vocabulary loaded ({} words)", crate::lexicon::bulk_vocab::WORDS.len());
}

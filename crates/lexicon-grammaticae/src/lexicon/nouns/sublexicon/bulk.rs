// lexicon/nouns/sublexicon/bulk.rs - Register the noun-classified bulk vocabulary.
//
// The headwords in `crate::lexicon::bulk_vocab::WORDS` that `classify` deems
// nouns are registered as singular nouns and tagged inanimate. Verb- and
// adjective-classified words are registered by the verb and adjective loaders
// instead. The thesaurus mirror (thesaurus/bulk.rs) reflects all three.

use super::super::super::{Lexicon, WordType};
use crate::lexicon::bulk_vocab::{self, BulkPos};

pub fn load(lexicon: &mut Lexicon) {
    let mut n = 0;
    for &w in bulk_vocab::WORDS {
        if bulk_vocab::classify(w) == BulkPos::Noun {
            lexicon.add_word(w, WordType::NounSg);
            super::super::animacy::tag(w, super::super::animacy::Animacy::Inanimate);
            n += 1;
        }
    }
    println!("   ✓ Bulk nouns loaded ({n} words)");
}

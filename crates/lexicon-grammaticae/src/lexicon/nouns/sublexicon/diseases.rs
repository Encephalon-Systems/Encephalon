// lexicon/nouns/sublexicon/diseases.rs - Disease / illness nouns.
//
// A dedicated medical-disease sublexicon, kept separate from the broader `health`
// module (facilities, personnel, medications) for separation of concerns. These
// are the named illnesses that recur in biographical and historical prose,
// usually as causes of death ("died of tuberculosis", "a cholera epidemic").
// All are inanimate singular nouns; their thesaurus glosses live in the matching
// `thesaurus/nouns/diseases.rs`.

use super::super::super::{Lexicon, WordType};

const DISEASES: &[&str] = &[
    "tuberculosis", "cholera", "smallpox", "malaria", "influenza", "pneumonia",
    "typhoid", "dysentery", "measles", "polio", "cancer", "diabetes", "leprosy",
    "plague", "scurvy",
];

pub fn load(lexicon: &mut Lexicon) {
    for &w in DISEASES {
        lexicon.add_word(w, WordType::NounSg);
        super::super::animacy::tag(w, super::super::animacy::Animacy::Inanimate);
    }
}

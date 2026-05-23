// lexicon/nouns/mod.rs - Noun module

mod rules;
mod sublexicon;

use super::{Lexicon, WordType};
use rules::{apply_plural_rules, load_irregular_plurals};
use sublexicon::load_sublexicon;

pub use rules::detect_noun_form;

pub fn load_nouns(lexicon: &mut Lexicon) {
    // Step 1: load singular base forms from all domain sublexicons
    load_sublexicon(lexicon);

    // Step 2: load irregular plurals (men, children, etc.)
    load_irregular_plurals(lexicon);

    // Step 3: generate regular plurals from all known singulars
    apply_plural_rules(lexicon);

    let sg_count = lexicon.list_words_by_type(&WordType::NounSg).len();
    let pl_count = lexicon.list_words_by_type(&WordType::NounPl).len();
    println!("✓ Nouns loaded ({} sg, {} pl)", sg_count, pl_count);
}
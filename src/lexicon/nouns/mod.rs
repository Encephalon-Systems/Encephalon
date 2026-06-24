// lexicon/nouns/mod.rs - Noun module

pub mod animacy;
mod homograph_nouns;
mod rules;
mod sublexicon;

use super::{Lexicon, WordType};
use rules::{apply_plural_rules, load_irregular_plurals};
use sublexicon::load_sublexicon;

pub use rules::detect_noun_form;

pub fn load_nouns(lexicon: &mut Lexicon) {
    // Step 1: load singular base forms from all domain sublexicons
    load_sublexicon(lexicon);

    // Step 1.5: fill tagging gaps from the noun thesaurus. Every noun the
    // dictionary defines should be taggable as a noun, so the two lists can't
    // drift. A headword that lacks any noun reading gets a NounSg — which also
    // rescues nouns that were only present as a (spurious) verb, e.g. "tuxedo"
    // and "chisel", previously definable yet untaggable as nouns.
    load_thesaurus_gap_nouns(lexicon);

    // Step 1.6: add noun readings for ~200 common verb/noun homographs the
    // lexicon had as verb-only ("the attack", "a challenge", "his experience").
    homograph_nouns::load(lexicon);

    // Step 2: load irregular plurals (men, children, etc.)
    load_irregular_plurals(lexicon);

    // Step 3: generate regular plurals from all known singulars
    apply_plural_rules(lexicon);

    let sg_count = lexicon.list_words_by_type(&WordType::NounSg).len();
    let pl_count = lexicon.list_words_by_type(&WordType::NounPl).len();
    let (animate, inanimate) = animacy::counts();
    println!("✓ Nouns loaded ({} sg, {} pl)", sg_count, pl_count);
    println!("   ✓ Animacy tags: {} animate, {} inanimate", animate, inanimate);
}

/// Register a `NounSg` for every noun-thesaurus headword that has no noun
/// reading yet. Skips multi-word and non-alphabetic keys (the tagger works on
/// single lowercase tokens). A word that already tags as NounSg/NounPl is left
/// alone; one known only as another part of speech (a spurious verb, say) gains
/// its missing noun reading rather than being skipped, since every noun-
/// thesaurus headword is by definition a noun.
fn load_thesaurus_gap_nouns(lexicon: &mut Lexicon) {
    for word in crate::lexicon::thesaurus::noun_headwords() {
        if !word.bytes().all(|b| b.is_ascii_lowercase()) {
            continue; // multi-word ("frying pan") or hyphenated → not one token
        }
        if lexicon.has_type(word, &WordType::NounSg) || lexicon.has_type(word, &WordType::NounPl) {
            continue; // already taggable as a noun
        }
        lexicon.add_word(word, WordType::NounSg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::Lexicon;

    #[test]
    fn every_thesaurus_noun_is_taggable() {
        // Drift guard for the dictionary ↔ tagger boundary: a noun the thesaurus
        // defines must be taggable as a noun. Single-token headwords only (the
        // tagger works on single lowercase tokens).
        let mut lex = Lexicon::new();
        lex.load_all();
        for word in crate::lexicon::thesaurus::noun_headwords() {
            if !word.bytes().all(|b| b.is_ascii_lowercase()) {
                continue;
            }
            assert!(
                lex.has_type(word, &WordType::NounSg) || lex.has_type(word, &WordType::NounPl),
                "thesaurus noun '{}' is not taggable as a noun (drift!)",
                word
            );
        }
    }
}
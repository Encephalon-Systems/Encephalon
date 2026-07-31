// patterns/copular_proper_predicates.rs - "My biological mother is Jovetta."
//
// The third report of the same shape of gap, so it is worth stating plainly:
// this grammar keeps authoring PROPER-NOUN PREDICATES for whichever subject
// happened to be in front of the author, and no others. proper_noun.rs covers
// proper nouns as SUBJECTS; possessive_proper_predicates.rs covers possessive
// subjects with a proper-noun predicate; passive_naming.rs covers the naming
// passive. What none of them covered is the plainest case of all — an ordinary
// noun phrase carrying a MODIFIER.
//
// "My mother is Jovetta." validated. "The mother is Jovetta." validated.
// "My biological mother is Jovetta." did not, because one adjective in the
// subject changes the slot sequence and nothing carried that shape.
//
// So this module authors the cross-product properly: modified subject NPs
// against the proper-noun predicates, rather than one more single case.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // Subject NPs with modifiers — the half that kept being missed. The
    // unmodified shapes ("my mother", "the mother") already validate, and are
    // listed here too so the family is complete rather than incidentally so.
    let subjects: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(NounSg)],                            // my mother
        vec![r(Determiner), r(Adjective), r(NounSg)],              // my biological mother
        vec![r(Determiner), r(Adjective), r(Adjective), r(NounSg)],// my dear old mother
        vec![r(Adjective), r(NounSg)],                             // biological mother
        vec![r(Determiner), r(NounSg), r(NounSg)],                 // my birth mother
        vec![r(Determiner), r(NounPl)],                            // my mothers
        vec![r(Determiner), r(Adjective), r(NounPl)],              // my biological mothers
        vec![r(NounPl)],                                           // mothers
    ];

    // Proper-noun predicates.
    let predicates: Vec<Vec<Slot>> = vec![
        vec![r(VerbBe), r(ProperNoun)],                                    // is Jovetta
        vec![r(VerbBe), r(ProperNoun), r(ProperNoun)],                     // is Jovetta Smith
        vec![r(VerbBe), r(ProperNoun), r(Conjunction), r(ProperNoun)],     // are Jovetta and Brenda
        vec![r(VerbBe), r(Adverb), r(ProperNoun)],                         // is simply Jovetta
    ];

    let mut i = 0usize;
    for subj in &subjects {
        for pred in &predicates {
            let mut slots = subj.clone();
            slots.extend(pred.iter().cloned());
            lexicon.add_pattern_with_purpose(&format!("copprop_{:03}", i), slots, s.clone());
            i += 1;
        }
    }
}

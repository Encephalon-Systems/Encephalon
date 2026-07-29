// patterns/possessive_proper_predicates.rs - "My mother's name is Jovetta."
//
// Reported missing. The diagnosis is worth recording, because the surface
// symptom pointed somewhere else entirely: "My mother's name is MARY" validated
// while "...is JOVETTA" did not, which looks like a vocabulary problem — an
// unknown name. It is not. Jovetta resolves ProperNoun and works fine
// everywhere else ("Jovetta saw the boy", "The boy saw Jovetta", "My name is
// Jovetta"); Mary only succeeded because a common first name also carries a
// NOUN reading the matcher could fall back on, and a pattern existed for that.
//
// The real gap is structural: a possessive subject ("my mother's name" —
// Determiner Determiner NounSg, since 's resolves Determiner) followed by a
// copula and a PROPER NOUN predicate. The same subject with an adjective
// predicate ("his brother's car is red") or a determined nominal one ("my
// mother's name is a secret") already validated, so only the proper-noun
// predicate was unreachable — which is precisely the case naming somebody.
//
// That is why the fix is patterns rather than adding "jovetta" to the name
// list: the frame was blocked for EVERY name the lexicon does not ship, which
// is most of them.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // Possessive subject NPs. The possessive 's resolves Determiner, so these
    // read as two determiners in a row — the shape that made the frame easy to
    // miss when authoring by intuition.
    let subjects: Vec<Vec<Slot>> = vec![
        vec![r(Determiner), r(Determiner), r(NounSg)],                 // my mother's name
        vec![r(Determiner), r(Determiner), r(NounPl)],                 // my brother's names
        vec![r(Determiner), r(Adjective), r(Determiner), r(NounSg)],   // my dear mother's name
        vec![r(Determiner), r(Determiner), r(Adjective), r(NounSg)],   // my mother's full name
        vec![r(Determiner), r(NounSg), r(Determiner), r(NounSg)],      // the boy next door's name
        // PLURAL possessive: "my mothers' names". The tokenizer drops a
        // trailing apostrophe, so unlike "mother's" (which absorbs the clitic
        // and resolves Determiner) this arrives as two plain plural nouns —
        // there is nothing left in the token to mark the possessive.
        vec![r(Determiner), r(NounPl), r(NounPl)],                     // my mothers' names
        vec![r(Determiner), r(NounPl), r(NounSg)],                     // my mothers' house
    ];

    // Proper-noun predicates, which is the half that was missing.
    let predicates: Vec<Vec<Slot>> = vec![
        vec![r(VerbBe), r(ProperNoun)],                                       // is Jovetta
        vec![r(VerbBe), r(ProperNoun), r(ProperNoun)],                        // is Jovetta Smith
        vec![r(VerbBe), r(ProperNoun), r(Conjunction), r(ProperNoun)],        // are Jovetta and Rex
        vec![r(VerbBe), r(Adverb), r(ProperNoun)],                            // is simply Jovetta
        vec![r(VerbBe), r(ProperNoun), r(Preposition), r(Determiner), r(NounSg)], // is Jovetta from the village
    ];

    let mut i = 0usize;
    for subj in &subjects {
        for pred in &predicates {
            let mut slots = subj.clone();
            slots.extend(pred.iter().cloned());
            lexicon.add_pattern_with_purpose(&format!("possprop_{:03}", i), slots, s.clone());
            i += 1;
        }
    }
}

// patterns/passive_naming.rs - "The mother is named Jovetta."
//
// Reported missing, and the report pointed at the wrong culprit: it arrived as
// "One mother is named Jovetta." fails, which looks like a problem with the
// numeral determiner "one". It is not — the CONTROL "The mother is named
// Jovetta." fails identically, and so does "He is named Rex." What actually
// fails is the naming passive itself.
//
// The bare passive already validated ("The mother is named."), and so did the
// passive with a retained COMMON-noun object ("He was given a book" — see
// passive_ditransitive.rs). Only the PROPER-noun complement was unreachable,
// which is precisely the case that names somebody — the whole point of the
// construction. Same shape of gap as possessive_proper_predicates.rs, and worth
// noting twice: proper-noun predicate slots are the ones this grammar keeps
// forgetting to author.
//
// Precision note: the participle slot is a plain VerbPast, so this admits
// "The dog is chased Rex" as well as "The dog is named Rex". That is not a new
// loosening — passive_ditransitive.rs already accepts "He was chased a book" on
// exactly the same typed-slot basis, and slots cannot be pinned to particular
// words. Narrowing the family would mean narrowing that one too.

use crate::lexicon::{Lexicon, PatternPurpose, Slot, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // Subject NPs. "One mother" and "the mother" are the same shape here, since
    // the numeral resolves Determiner.
    let subjects: Vec<Vec<Slot>> = vec![
        vec![r(PronounSubj)],                                    // he
        vec![r(ProperNoun)],                                     // Brenda
        vec![r(ProperNoun), r(Conjunction), r(ProperNoun)],      // Brenda and Jovetta
        vec![r(Determiner), r(NounSg)],                          // the / one mother
        vec![r(Determiner), r(NounPl)],                          // the mothers
        vec![r(NounSg)],                                         // mother
        vec![r(NounPl)],                                         // mothers
        vec![r(Determiner), r(Adjective), r(NounSg)],            // the eldest mother
        vec![r(Determiner), r(Adjective), r(NounPl)],            // the eldest mothers
        vec![r(Determiner), r(Determiner), r(NounSg)],           // my mother's dog
        // Partitive: "one of my mothers", "each of the boys". The quantifier
        // resolves Determiner (see rule 0-one-of), so this is the same shape
        // whichever quantifier heads it.
        vec![r(Determiner), r(Preposition), r(Determiner), r(NounPl)],
        vec![r(Determiner), r(Preposition), r(NounPl)],          // one of my mothers / one of dogs
    ];

    // The complement half, which is what was missing.
    let predicates: Vec<Vec<Slot>> = vec![
        vec![r(VerbBe), r(VerbPast), r(ProperNoun)],                        // is named Jovetta
        vec![r(VerbBe), r(VerbPast), r(ProperNoun), r(ProperNoun)],         // is named Jovetta Smith
        // "are named Brenda and Jovetta" — two people named at once, which is
        // how a plural subject is usually spelled out.
        vec![
            r(VerbBe), r(VerbPast), r(ProperNoun), r(Conjunction), r(ProperNoun),
        ],
        vec![r(VerbBe), r(Adverb), r(VerbPast), r(ProperNoun)],             // is properly named Jovetta
        vec![r(VerbBe), r(VerbPast), r(Adverb), r(ProperNoun)],             // is named simply Jovetta
    ];

    let mut i = 0usize;
    for subj in &subjects {
        for pred in &predicates {
            let mut slots = subj.clone();
            slots.extend(pred.iter().cloned());
            lexicon.add_pattern_with_purpose(&format!("psvname_{:03}", i), slots, s.clone());
            i += 1;
        }
    }
}

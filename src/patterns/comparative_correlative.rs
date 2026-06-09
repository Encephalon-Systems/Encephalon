// patterns/comparative_correlative.rs - The "the X-er, the Y-er" comparative-
// correlative construction (paired proportional clauses).
// "The more you eat, the fatter you get", "The harder you work, the luckier you get",
// "The more the better", "The sooner we leave, the better".
//
// Tagging notes: each clause opens with "the" → Determiner. The comparative word
// resolves to Adverb ("more") or Adjective ("harder") in the first clause and to a
// NounSg homograph ("fatter"/"better"/"luckier") in the second. Both realizations
// are covered. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "The more you eat, the fatter you get" (more→Adverb, fatter→NounSg)
    lexicon.add_pattern_with_purpose("cmpcorr_more_clause_get", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbPl),
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // "The harder you work, the luckier you get" (harder→Adjective, luckier→NounSg)
    lexicon.add_pattern_with_purpose("cmpcorr_adj_clause_get", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbPl),
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbBase),
    ], s.clone());
    // present-singular second clause: "The more she reads, the smarter she gets"
    lexicon.add_pattern_with_purpose("cmpcorr_more_clause_getsg", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbSg),
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbSg),
    ], s.clone());
    // with an object: "The more books you read, the more you learn"
    lexicon.add_pattern_with_purpose("cmpcorr_more_obj_clause", vec![
        r(Determiner), r(Adverb), r(NounPl), r(PronounSubj), r(VerbPl),
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());
    // elliptical "The more, the better" / "The sooner, the better"
    lexicon.add_pattern_with_purpose("cmpcorr_more_the_better", vec![
        r(Determiner), r(Adverb), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpcorr_adj_the_better", vec![
        r(Determiner), r(Adjective), r(Determiner), r(NounSg),
    ], s.clone());
    // "The sooner we leave, the better" (first clause full, second elliptical)
    lexicon.add_pattern_with_purpose("cmpcorr_adv_clause_the_better", vec![
        r(Determiner), r(Adverb), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cmpcorr_adj_clause_the_better", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    // be-clause second half: "The older he gets, the wiser he is"
    lexicon.add_pattern_with_purpose("cmpcorr_adj_get_clause_be", vec![
        r(Determiner), r(Adjective), r(PronounSubj), r(VerbSg),
        r(Determiner), r(NounSg), r(PronounSubj), r(VerbBe),
    ], s);
}

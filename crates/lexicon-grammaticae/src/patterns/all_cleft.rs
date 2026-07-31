// patterns/all_cleft.rs - "all"-cleft / restrictive "all (that)" pseudo-clefts.
// "All I want is rest", "All she did was cry", "All that matters is effort",
// "All he could do was wait".
//
// Tagging notes: leading "all" → Determiner; the clause is a reduced relative
// (no overt "that"); the matrix copula links to an NP or bare-infinitive predicate.
// All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "All SUBJ VERB is NOUN"
    lexicon.add_pattern_with_purpose("allcleft_subj_vpl_be_noun", vec![
        r(Determiner), r(PronounSubj), r(VerbPl), r(VerbBe), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vsg_be_noun", vec![
        r(Determiner), r(PronounSubj), r(VerbSg), r(VerbBe), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vpast_be_noun", vec![
        r(Determiner), r(PronounSubj), r(VerbPast), r(VerbBe), r(NounSg),
    ], s.clone());

    // "All SUBJ did was VERB(base)"
    lexicon.add_pattern_with_purpose("allcleft_subj_vpast_be_vbase", vec![
        r(Determiner), r(PronounSubj), r(VerbPast), r(VerbBe), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vpl_be_vbase", vec![
        r(Determiner), r(PronounSubj), r(VerbPl), r(VerbBe), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vpast_be_vbase_obj", vec![
        r(Determiner), r(PronounSubj), r(VerbPast), r(VerbBe), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // "All SUBJ VERB is det noun"
    lexicon.add_pattern_with_purpose("allcleft_subj_vpl_be_det_noun", vec![
        r(Determiner), r(PronounSubj), r(VerbPl), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vsg_be_det_noun", vec![
        r(Determiner), r(PronounSubj), r(VerbSg), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    // "All SUBJ VERB is to VERB"
    lexicon.add_pattern_with_purpose("allcleft_subj_vpl_be_to_vbase", vec![
        r(Determiner), r(PronounSubj), r(VerbPl), r(VerbBe), r(Preposition), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vpast_be_to_vbase", vec![
        r(Determiner), r(PronounSubj), r(VerbPast), r(VerbBe), r(Preposition), r(VerbBase),
    ], s.clone());

    // "All that VERB is NOUN" (overt that)
    lexicon.add_pattern_with_purpose("allcleft_that_vsg_be_noun", vec![
        r(Determiner), r(Conjunction), r(VerbSg), r(VerbBe), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_that_vsg_be_adj", vec![
        r(Determiner), r(Conjunction), r(VerbSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // "All SUBJ VERB OBJECT is NOUN"
    lexicon.add_pattern_with_purpose("allcleft_subj_aux_vbase_be_noun", vec![
        r(Determiner), r(PronounSubj), r(Auxiliary), r(VerbBase), r(VerbBe), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_aux_vbase_be_vbase", vec![
        r(Determiner), r(PronounSubj), r(Auxiliary), r(VerbBase), r(VerbBe), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("allcleft_subj_vpast_be_adj", vec![
        r(Determiner), r(PronounSubj), r(VerbPast), r(VerbBe), r(Adjective),
    ], s);
}

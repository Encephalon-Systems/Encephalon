// patterns/far_instead_gerund.rs - fronted "Far from / Instead of + gerund" adjuncts.
// "Far from helping he hindered", "Instead of leaving he stayed",
// "Rather than complaining she acted".
//
// Tagging notes: "far"/"instead"/"rather" → Adverb, "from"/"of"/"than" → Preposition,
// the gerund → VerbIng. The main clause follows. All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ADV PREP GERUND + SUBJ VERB
    lexicon.add_pattern_with_purpose("farinst_ving_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_subj_vsg", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_subj_vpl", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_det_noun_vpast", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_det_noun_vsg", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());

    // gerund with its own object: "Instead of reading a book he slept"
    lexicon.add_pattern_with_purpose("farinst_ving_obj_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(Determiner), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_pronobj_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounObj), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // main clause with object/complement
    lexicon.add_pattern_with_purpose("farinst_ving_subj_vpast_obj", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_subj_be_adj", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());

    // medial: "He hindered far from helping" (rarer) and main + adjunct
    lexicon.add_pattern_with_purpose("farinst_subj_vpast_adv_prep_ving", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Preposition), r(VerbIng),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_subj_vsg_adv_prep_ving", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Preposition), r(VerbIng),
    ], s.clone());

    // "Rather than VERB(base) he VERB" — bare infinitive after "rather than"
    lexicon.add_pattern_with_purpose("farinst_than_vbase_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbBase), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_than_vbase_subj_vsg", vec![
        r(Adverb), r(Preposition), r(VerbBase), r(PronounSubj), r(VerbSg),
    ], s.clone());

    // adverbial main clause
    lexicon.add_pattern_with_purpose("farinst_ving_subj_vpast_adv", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(PronounSubj), r(VerbPast), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("farinst_ving_adv_subj_vpast", vec![
        r(Adverb), r(Preposition), r(VerbIng), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s);
}

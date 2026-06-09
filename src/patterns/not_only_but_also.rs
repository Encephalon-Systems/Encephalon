// patterns/not_only_but_also.rs - "not only ... but also ..." correlative coordination.
// "He not only sings but also dances", "She not only writes but also edits",
// "They not only arrived late but also left early".
//
// Tagging notes: "not" → Adverb, "only" → Adverb, "but" → Conjunction,
// "also" → Adverb. The two coordinated predicates agree with the shared subject.
// All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // SUBJ not only VERB but also VERB
    lexicon.add_pattern_with_purpose("notonly_subj_vsg_vsg", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbSg), r(Conjunction), r(Adverb), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_subj_vpl_vpl", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbPl), r(Conjunction), r(Adverb), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_subj_vpast_vpast", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbPast), r(Conjunction), r(Adverb), r(VerbPast),
    ], s.clone());

    // with objects on each conjunct
    lexicon.add_pattern_with_purpose("notonly_subj_vsg_obj_vsg_obj", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbSg), r(Determiner), r(NounSg), r(Conjunction), r(Adverb), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_subj_vpast_obj_vpast_obj", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbPast), r(Determiner), r(NounSg), r(Conjunction), r(Adverb), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());

    // copular conjuncts: "not only clever but also kind"
    lexicon.add_pattern_with_purpose("notonly_subj_be_adj_adj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Adjective), r(Conjunction), r(Adverb), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_subj_be_noun_noun", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(Determiner), r(NounSg), r(Conjunction), r(Adverb), r(Determiner), r(NounSg),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("notonly_detnoun_vsg_vsg", vec![
        r(Determiner), r(NounSg), r(Adverb), r(Adverb), r(VerbSg), r(Conjunction), r(Adverb), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_detnoun_vpl_vpl", vec![
        r(Determiner), r(NounPl), r(Adverb), r(Adverb), r(VerbPl), r(Conjunction), r(Adverb), r(VerbPl),
    ], s.clone());

    // adverbial conjuncts: "not only quickly but also quietly"
    lexicon.add_pattern_with_purpose("notonly_subj_vpast_adv_adv", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbPast), r(Adverb), r(Conjunction), r(Adverb), r(Adverb),
    ], s.clone());

    // fronted "Not only did SUBJ VERB but SUBJ VERB" (negative inversion variant)
    lexicon.add_pattern_with_purpose("notonly_front_vpast_subj_vpast", vec![
        r(Adverb), r(Adverb), r(VerbPast), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // "not only" + noun objects
    lexicon.add_pattern_with_purpose("notonly_subj_vsg_obj_vsg_pron", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbSg), r(PronounObj), r(Conjunction), r(Adverb), r(VerbSg), r(PronounObj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_subj_vpl_adv_vpl_adv", vec![
        r(PronounSubj), r(Adverb), r(Adverb), r(VerbPl), r(Adverb), r(Conjunction), r(Adverb), r(VerbPl), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("notonly_subj_be_ving_ving", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(Adverb), r(VerbIng), r(Conjunction), r(Adverb), r(VerbIng),
    ], s);
}

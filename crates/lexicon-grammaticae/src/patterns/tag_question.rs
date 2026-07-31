// patterns/tag_question.rs - canonical tag questions (statement + reversed tag).
// "You like it, don't you", "She is here, is she", "He left, didn't he".
//
// Tagging notes: the tag reuses an auxiliary/copula + a subject pronoun. Without
// punctuation the resolver tags the tag verb as a finite verb (VerbPl/VerbBe/VerbPast)
// and the trailing pronoun as PronounSubj. Treated as COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "You like it, do you" / "They know him, do they"
    // ("it" can resolve to PronounSubj, so both object taggings are covered)
    lexicon.add_pattern_with_purpose("tagq_subj_vpl_pronobj_vpl_subj", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(VerbPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_vpl_pronsubj_vpl_subj", vec![
        r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_vsg_pronsubj_vsg_subj", vec![
        r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_vsg_pronobj_vsg_subj", vec![
        r(PronounSubj), r(VerbSg), r(PronounObj), r(VerbSg), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_vpast_pronobj_vpast_subj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbPast), r(PronounSubj),
    ], s.clone());

    // copular: "She is here, is she" / "He is tired, is he"
    lexicon.add_pattern_with_purpose("tagq_subj_be_adv_be_subj", vec![
        r(PronounSubj), r(VerbBe), r(Adverb), r(VerbBe), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_be_adj_be_subj", vec![
        r(PronounSubj), r(VerbBe), r(Adjective), r(VerbBe), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_be_det_noun_be_subj", vec![
        r(PronounSubj), r(VerbBe), r(Determiner), r(NounSg), r(VerbBe), r(PronounSubj),
    ], s.clone());

    // auxiliary tag: "You can swim, can you" / "He will come, will he"
    lexicon.add_pattern_with_purpose("tagq_subj_aux_vbase_aux_subj", vec![
        r(PronounSubj), r(Auxiliary), r(VerbBase), r(Auxiliary), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_aux_vpl_aux_subj", vec![
        r(PronounSubj), r(Auxiliary), r(VerbPl), r(Auxiliary), r(PronounSubj),
    ], s.clone());

    // intransitive verb + tag: "They left, did they"
    lexicon.add_pattern_with_purpose("tagq_subj_vpast_vpast_subj", vec![
        r(PronounSubj), r(VerbPast), r(VerbPast), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_vpl_vpl_subj", vec![
        r(PronounSubj), r(VerbPl), r(VerbPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_vsg_vsg_subj", vec![
        r(PronounSubj), r(VerbSg), r(VerbSg), r(PronounSubj),
    ], s.clone());

    // det+noun subject statement + pronoun tag
    lexicon.add_pattern_with_purpose("tagq_detnoun_be_adj_be_subj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Adjective), r(VerbBe), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_detnoun_vpl_vpl_subj", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(VerbPl), r(PronounSubj),
    ], s.clone());

    // verb + det noun object + tag
    lexicon.add_pattern_with_purpose("tagq_subj_vpl_det_noun_vpl_subj", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(VerbPl), r(PronounSubj),
    ], s.clone());
    lexicon.add_pattern_with_purpose("tagq_subj_be_ving_be_subj", vec![
        r(PronounSubj), r(VerbBe), r(VerbIng), r(VerbBe), r(PronounSubj),
    ], s);
}

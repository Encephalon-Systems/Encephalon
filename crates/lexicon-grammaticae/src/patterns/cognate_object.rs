// patterns/cognate_object.rs - cognate-object constructions where an intransitive
// verb takes a noun-phrase echoing its own meaning.
//   "She danced a slow dance." / "He fought a good fight." / "They lived a good life."
//   "She sang a sad song."
//
// Tagging: subject + finite verb + a determiner-headed (often adjective-modified)
// NP cognate with the verb. COMPLETE SENTENCES. Note: the verb-transitivity check
// rejects strictly intransitive verbs with an object, so these frames cover the
// ambitransitive cognate verbs (dance, sing, fight, live, ...).

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    lexicon.add_pattern_with_purpose("cogn_subj_vpast_det_adj_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_subj_vpast_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_detnoun_vpast_det_adj_noun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_subj_vsg_det_adj_noun", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_subj_vpast_det_adj_adj_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_subj_vpast_det_noun_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_subj_vpast_det_adj_noun_adv", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(Adjective), r(NounSg), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("cogn_detnounpl_vpl_det_adj_noun", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Determiner), r(Adjective), r(NounSg),
    ], s);
}

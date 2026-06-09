// patterns/measure_duration.rs - measure / duration / cost objects after verbs.
// "He ran for three hours", "It cost me ten dollars", "The meeting lasted two hours",
// "He weighs sixty kilos", "She waited ten minutes".
//
// Tagging notes: "for" → Conjunction before a duration; the measure phrase is
// Number + NounPl; "cost" with no -s after "it" → VerbBase. These are intransitive/
// measure complements, not true direct objects. COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ VERB for NUMBER NOUNpl"  (for → Conjunction)
    lexicon.add_pattern_with_purpose("measure_vpast_for_num_nounpl", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_vsg_for_num_nounpl", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_vpl_for_num_nounpl", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_detnoun_vpast_for_num_nounpl", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Conjunction), r(Number), r(NounPl),
    ], s.clone());

    // "SUBJ VERB NUMBER NOUNpl" (bare measure: lasted/weighs/costs two hours)
    lexicon.add_pattern_with_purpose("measure_vpast_num_nounpl", vec![
        r(PronounSubj), r(VerbPast), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_vsg_num_nounpl", vec![
        r(PronounSubj), r(VerbSg), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_detnoun_vpast_num_nounpl", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_detnoun_vsg_num_nounpl", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Number), r(NounPl),
    ], s.clone());

    // "It cost PRON NUMBER NOUNpl" (cost → VerbBase after it)
    lexicon.add_pattern_with_purpose("measure_it_vbase_pronobj_num_nounpl", vec![
        r(PronounSubj), r(VerbBase), r(PronounObj), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_it_vbase_num_nounpl", vec![
        r(PronounSubj), r(VerbBase), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_detnoun_vsg_pronobj_num_nounpl", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(PronounObj), r(Number), r(NounPl),
    ], s.clone());

    // "SUBJ VERB NUMBER NOUNpl ADV" / "for NUMBER NOUNpl ADV"
    lexicon.add_pattern_with_purpose("measure_vpast_num_nounpl_adv", vec![
        r(PronounSubj), r(VerbPast), r(Number), r(NounPl), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_vpast_for_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());

    // measure complement after copula: "It is two meters long"
    lexicon.add_pattern_with_purpose("measure_be_num_nounpl_adj", vec![
        r(PronounSubj), r(VerbBe), r(Number), r(NounPl), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("measure_detnoun_be_num_nounpl_adj", vec![
        r(Determiner), r(NounSg), r(VerbBe), r(Number), r(NounPl), r(Adjective),
    ], s);
}

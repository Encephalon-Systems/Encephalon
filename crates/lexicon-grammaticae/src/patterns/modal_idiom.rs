// patterns/modal_idiom.rs - "had better" and "would rather" semi-modal idioms.
// "You had better leave", "I would rather go home", "She would rather not stay",
// "They had better not be late".
//
// Tagging notes: "had" → VerbPast, "better" → VerbBase after it; "would" → Auxiliary,
// "rather" → Adverb, and the lexical verb is VerbPl/VerbBase. The bare complement
// has no "to". All COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ had better VERB"  ("better" resolves to VerbBase, complement to NounSg)
    lexicon.add_pattern_with_purpose("modid_had_better_nounsg", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_had_better_vbase", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_had_better_vbase_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_had_better_adv_vbase", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(Adverb), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_had_better_vbase_pronobj", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(VerbBase), r(PronounObj),
    ], s.clone());

    // "SUBJ would rather VERB"
    lexicon.add_pattern_with_purpose("modid_would_rather_vpl_noun", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbPl), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_would_rather_vpl", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_would_rather_vbase", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_would_rather_vpl_det_noun", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_would_rather_not_vbase", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(Adverb), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_would_rather_vbase_obj", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(VerbBase), r(Determiner), r(NounSg),
    ], s.clone());

    // "SUBJ would rather SUBJ VERB(past)" (counterfactual: "I would rather you stayed")
    lexicon.add_pattern_with_purpose("modid_would_rather_subj_vpast", vec![
        r(PronounSubj), r(Auxiliary), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // det+noun subject
    lexicon.add_pattern_with_purpose("modid_detnoun_had_better_vbase", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(VerbBase), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_detnoun_would_rather_vpl", vec![
        r(Determiner), r(NounSg), r(Auxiliary), r(Adverb), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("modid_had_better_not_vbase", vec![
        r(PronounSubj), r(VerbPast), r(VerbBase), r(Adverb), r(VerbBase),
    ], s);
}

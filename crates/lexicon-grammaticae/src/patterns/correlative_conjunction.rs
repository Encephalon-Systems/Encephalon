// patterns/correlative_conjunction.rs - Paired (correlative) conjunctions joining
// two phrases: both...and, either...or, neither...nor, not only...but also.
// "Both the cat and the dog slept", "Either he or she will win",
// "Neither the men nor the women agreed", "I like both tea and coffee".
//
// Tagging notes: "both" → Determiner; "either"/"neither" → Conjunction;
// "and"/"or"/"nor"/"but" → Conjunction; "not"/"only"/"also" → Adverb. A correlative
// SUBJECT joins two singular nouns, so the agreement walk would lock onto the first
// (singular) noun — these subject frames therefore use a past-tense verb (exempt)
// or a modal (Auxiliary, which bypasses the plural check). Object-position
// correlatives are agreement-safe. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // BOTH ... AND ... (subject), past / modal predicate
    // "Both the cat and the dog slept"
    // =========================================================
    lexicon.add_pattern_with_purpose("corr_both_subj_past", vec![
        r(Determiner), r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_both_subj_modal", vec![
        r(Determiner), r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(Auxiliary), r(VerbBase),
    ], s.clone());
    // "Both cats and dogs slept" (bare plural nouns)
    lexicon.add_pattern_with_purpose("corr_both_pl_subj_past", vec![
        r(Determiner), r(NounPl), r(Conjunction), r(NounPl), r(VerbPast),
    ], s.clone());

    // =========================================================
    // EITHER ... OR ... (subject)
    // "Either he or she will win"
    // =========================================================
    lexicon.add_pattern_with_purpose("corr_either_pron_modal", vec![
        r(Conjunction), r(PronounSubj), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_either_noun_past", vec![
        r(Conjunction), r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // =========================================================
    // NEITHER ... NOR ... (subject)
    // "Neither the men nor the women agreed"
    // =========================================================
    lexicon.add_pattern_with_purpose("corr_neither_pl_past", vec![
        r(Conjunction), r(Determiner), r(NounPl), r(Conjunction), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_neither_pron_modal", vec![
        r(Conjunction), r(PronounSubj), r(Conjunction), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_neither_noun_be_adj", vec![
        r(Conjunction), r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // =========================================================
    // NOT ONLY ... BUT ALSO ... (subject)
    // "Not only the boys but also the girls came"
    // =========================================================
    lexicon.add_pattern_with_purpose("corr_notonly_subj_past", vec![
        r(Adverb), r(Adverb), r(Determiner), r(NounPl), r(Conjunction), r(Adverb), r(Determiner), r(NounPl), r(VerbPast),
    ], s.clone());

    // =========================================================
    // OBJECT-POSITION correlatives (agreement-safe — real subject is first)
    // "I like both tea and coffee", "She speaks either French or German"
    // =========================================================
    lexicon.add_pattern_with_purpose("corr_obj_both_noun", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Conjunction), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_obj_both_noun_sg", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Conjunction), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_obj_either_noun", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(NounSg), r(Conjunction), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_obj_neither_noun", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(NounSg), r(Conjunction), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_obj_both_det_noun_and_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    // "I am both tired and hungry" (predicative adjectives)
    lexicon.add_pattern_with_purpose("corr_pred_both_adj", vec![
        r(PronounSubj), r(VerbBe), r(Determiner), r(Adjective), r(Conjunction), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_pred_either_adj", vec![
        r(PronounSubj), r(VerbBe), r(Conjunction), r(Adjective), r(Conjunction), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("corr_pred_neither_adj", vec![
        r(PronounSubj), r(VerbBe), r(Conjunction), r(Adjective), r(Conjunction), r(Adjective),
    ], s);
}

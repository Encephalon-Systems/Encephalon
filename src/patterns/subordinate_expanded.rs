// patterns/subordinate_expanded.rs - Purpose, reason, concession, and manner clauses
// "She studied so that she could pass", "He left because he was tired",
// "Although it rained, we went out", "He acts as if he knows everything"
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;

    // =========================================================
    // PURPOSE: main clause + "to" / "in order to" + verb
    // "She studied to pass", "He saved money to buy a car"
    // =========================================================

    lexicon.add_pattern_with_purpose("purp_sg3_verbpast_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("purp_subj_verbpast_to_verb_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("purp_sg3_verbpast_noun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl),
    ], s.clone());

    // "She studied so that she could pass" (so that + modal clause)
    lexicon.add_pattern_with_purpose("purp_sg3_verbpast_sothat_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
    ], s.clone());

    // =========================================================
    // REASON: main clause + "because/since/as" + clause
    // "He left because he was tired"
    // =========================================================

    lexicon.add_pattern_with_purpose("reason_sg3_verbpast_because_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    lexicon.add_pattern_with_purpose("reason_subj_verbpast_because_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    // "Because it rained, we stayed in" (initial reason clause)
    lexicon.add_pattern_with_purpose("reason_init_because_clause_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // CONCESSION: "although/though/even though" + clause
    // "Although it rained, we went out"
    // =========================================================

    lexicon.add_pattern_with_purpose("conc_init_although_clause_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    // "Although it rained, we went out" (main clause ends in a particle/adverb)
    lexicon.add_pattern_with_purpose("conc_init_although_clause_main_adv", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("conc_subj_verbpast_although_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
    ], s.clone());

    // "Although she was tired, she kept working" (concessive + adj clause)
    lexicon.add_pattern_with_purpose("conc_init_although_be_adj_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // MANNER: "as if / as though" + clause
    // "He acts as if he knows everything"
    // =========================================================

    lexicon.add_pattern_with_purpose("manner_sg3_verb_asif_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("manner_subj_verb_asif_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s.clone());

    // =========================================================
    // CONDITIONAL-LIKE: "unless / as long as" + clause
    // "We will go unless it rains"
    // =========================================================

    lexicon.add_pattern_with_purpose("cond_subj_modal_verb_unless_clause", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbSg),
    ], s.clone());

    // =========================================================
    // TIME: "before/after/until/while" + clause (final position)
    // "I will call you before I leave"
    // =========================================================

    lexicon.add_pattern_with_purpose("time_subj_modal_verb_pron_before_clause", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::VerbPl),
    ], s.clone());

    // "After she arrived, we ate" (initial time clause)
    lexicon.add_pattern_with_purpose("time_init_after_clause_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast),
    ], s);
}

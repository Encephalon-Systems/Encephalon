// patterns/gerund_infinitive_expanded.rs - Expanded gerund and infinitive patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // VERB + GERUND (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ger_anticipate_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_appreciate_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_avoid_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_consider_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_delay_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_deny_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_discuss_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_enjoy_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_finish_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_imagine_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_keep_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_mind_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_miss_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_practice_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_quit_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_recommend_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_regret_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_resist_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_risk_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_suggest_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("ger_tolerate_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // VERB + INFINITIVE (expanded)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inf_afford_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_agree_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_appear_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_arrange_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_ask_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_beg_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_care_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_choose_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_claim_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_decide_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_demand_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_deserve_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_expect_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_fail_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_hesitate_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_hope_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_learn_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_manage_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_need_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_offer_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_plan_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_prepare_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_pretend_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_promise_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_refuse_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_seem_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_tend_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_threaten_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_volunteer_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_wait_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_want_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inf_wish_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence);
}
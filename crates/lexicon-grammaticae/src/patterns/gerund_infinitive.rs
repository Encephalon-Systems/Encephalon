// patterns/gerund_infinitive.rs - Extended gerund and infinitive patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let _fragment = PatternPurpose::Fragment;
    
    // =====================================================
    // VERB + GERUND (enjoy doing, avoid doing, etc.)
    // =====================================================
    
    // I enjoy reading
    lexicon.add_pattern_with_purpose("ger_enjoy_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She avoids driving at night
    lexicon.add_pattern_with_purpose("ger_avoid_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbIng),
        o(WordType::Preposition), o(WordType::NounSg)
    ], sentence.clone());
    
    // They finished eating
    lexicon.add_pattern_with_purpose("ger_finish_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Do you mind waiting?
    lexicon.add_pattern_with_purpose("ger_mind_ing", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ], sentence.clone());
    
    // She practices speaking daily
    lexicon.add_pattern_with_purpose("ger_practice_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbIng),
        r(WordType::Adverb)
    ], sentence.clone());
    
    // We considered moving
    lexicon.add_pattern_with_purpose("ger_consider_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // He suggested leaving early
    lexicon.add_pattern_with_purpose("ger_suggest_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Adverb)
    ], sentence.clone());
    
    // I regret saying that
    lexicon.add_pattern_with_purpose("ger_regret_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Determiner)
    ], sentence.clone());
    
    // They keep complaining
    lexicon.add_pattern_with_purpose("ger_keep_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // VERB + INFINITIVE (want to do, need to do, etc.)
    // =====================================================
    
    // I want to leave
    lexicon.add_pattern_with_purpose("inf_want_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She needs to rest
    lexicon.add_pattern_with_purpose("inf_need_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // They learned to swim
    lexicon.add_pattern_with_purpose("inf_learn_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // We plan to travel
    lexicon.add_pattern_with_purpose("inf_plan_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // I hope to see you
    lexicon.add_pattern_with_purpose("inf_hope_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::PronounObj)
    ], sentence.clone());
    
    // She expects to win
    lexicon.add_pattern_with_purpose("inf_expect_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // He agreed to help
    lexicon.add_pattern_with_purpose("inf_agree_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // They decided to stay
    lexicon.add_pattern_with_purpose("inf_decide_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // VERB + OBJECT + INFINITIVE (want someone to do)
    // =====================================================
    
    // I want you to come
    lexicon.add_pattern_with_purpose("inf_want_obj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She needs him to help
    lexicon.add_pattern_with_purpose("inf_need_obj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // They told us to wait
    lexicon.add_pattern_with_purpose("inf_tell_obj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // The teacher asked us to study
    lexicon.add_pattern_with_purpose("inf_ask_obj_to_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // I would like you to meet her
    lexicon.add_pattern_with_purpose("inf_would_like_obj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    
    // =====================================================
    // ADJECTIVE + INFINITIVE
    // =====================================================
    
    // It is easy to do
    lexicon.add_pattern_with_purpose("inf_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // It's hard to believe
    lexicon.add_pattern_with_purpose("inf_it_is_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She is happy to help
    lexicon.add_pattern_with_purpose("inf_subj_be_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // They were ready to leave
    lexicon.add_pattern_with_purpose("inf_past_be_adj_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // NOUN + INFINITIVE
    // =====================================================
    
    // I have work to do
    lexicon.add_pattern_with_purpose("inf_noun_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // There's nothing to say
    lexicon.add_pattern_with_purpose("inf_there_nothing_to_verb", vec![
        r(WordType::VerbBe), r(WordType::NounSg), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // She has a story to tell
    lexicon.add_pattern_with_purpose("inf_have_noun_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // GERUND PHRASES AS SUBJECTS
    // =====================================================
    
    // Running is fun
    lexicon.add_pattern_with_purpose("gerund_phrase_subject_is_adj", vec![
        r(WordType::VerbIng), o(WordType::Determiner), o(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // Swimming requires practice
    lexicon.add_pattern_with_purpose("gerund_phrase_subject_requires_verb", vec![
        r(WordType::VerbIng), o(WordType::Determiner), o(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // Eating healthy is important
    lexicon.add_pattern_with_purpose("gerund_phrase_with_object", vec![
        r(WordType::VerbIng), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // Traveling abroad expands your mind
    lexicon.add_pattern_with_purpose("gerund_phrase_complex_subject", vec![
        r(WordType::VerbIng), r(WordType::Adverb), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // VERB + GERUND vs INFINITIVE (different meanings)
    // =====================================================
    
    // I stopped smoking (quit)
    lexicon.add_pattern_with_purpose("ger_stop_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // I stopped to smoke (in order to)
    lexicon.add_pattern_with_purpose("inf_stop_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // I remember locking the door
    lexicon.add_pattern_with_purpose("ger_remember_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // I remembered to lock the door
    lexicon.add_pattern_with_purpose("inf_remember_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // PREPOSITION + GERUND
    // =====================================================
    
    // Thank you for coming
    lexicon.add_pattern_with_purpose("ger_prep_thank_for", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Preposition), r(WordType::VerbIng)
    ], sentence.clone());
    
    // I'm interested in learning
    lexicon.add_pattern_with_purpose("ger_be_adj_prep_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbIng)
    ], sentence.clone());
    
    // She apologized for being late
    lexicon.add_pattern_with_purpose("ger_apologize_for_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbIng),
        r(WordType::Adjective)
    ], sentence.clone());
    
    // They succeeded in passing the test
    lexicon.add_pattern_with_purpose("ger_succeed_in_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence);
}
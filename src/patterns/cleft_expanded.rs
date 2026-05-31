// patterns/cleft_expanded.rs - Expanded cleft sentence patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // It-cleft with adjective
    lexicon.add_pattern_with_purpose("cleft_it_be_adj_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // It-cleft with adverb
    lexicon.add_pattern_with_purpose("cleft_it_be_adv_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // It-cleft with prepositional phrase
    lexicon.add_pattern_with_purpose("cleft_it_be_prep_noun_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Wh-cleft with verb (what I did was...)
    lexicon.add_pattern_with_purpose("cleft_what_subj_did_was_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::VerbPast), r(WordType::VerbBe), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Wh-cleft with infinitive (what I want is to...)
    lexicon.add_pattern_with_purpose("cleft_what_subj_want_is_to_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // All-cleft (all I need is...)
    lexicon.add_pattern_with_purpose("cleft_all_subj_need_is_noun", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // The reason-cleft (the reason is that...)
    lexicon.add_pattern_with_purpose("cleft_reason_is_that", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Negative cleft
    lexicon.add_pattern_with_purpose("cleft_it_was_not_noun_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
}
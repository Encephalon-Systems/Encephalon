// patterns/quasi_modals.rs - Quasi-modal patterns (used to, going to, supposed to, etc.)
// All quasi-modal patterns are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // USED TO (past habitual)
    // =====================================================
    
    // I used to smoke
    lexicon.add_pattern_with_purpose("quasi_used_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She used to live here
    lexicon.add_pattern_with_purpose("quasi_used_to_verb_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // They used to be friends
    lexicon.add_pattern_with_purpose("quasi_used_to_be_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbBe), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // Negative: didn't use to
    lexicon.add_pattern_with_purpose("quasi_didnt_use_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Question: Did you use to?
    lexicon.add_pattern_with_purpose("quasi_did_you_use_to_verb", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // GOING TO (future intention)
    // =====================================================
    
    // I am going to leave
    lexicon.add_pattern_with_purpose("quasi_am_going_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She is going to arrive
    lexicon.add_pattern_with_purpose("quasi_is_going_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // They are going to win
    lexicon.add_pattern_with_purpose("quasi_are_going_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Going to with object
    lexicon.add_pattern_with_purpose("quasi_going_to_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Negative: not going to
    lexicon.add_pattern_with_purpose("quasi_not_going_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // SUPPOSED TO (expectation)
    // =====================================================
    
    // I am supposed to work
    lexicon.add_pattern_with_purpose("quasi_am_supposed_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // He is supposed to call
    lexicon.add_pattern_with_purpose("quasi_is_supposed_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // They are supposed to wait
    lexicon.add_pattern_with_purpose("quasi_are_supposed_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // MEANT TO (intention/obligation)
    // =====================================================
    
    // I meant to call
    lexicon.add_pattern_with_purpose("quasi_meant_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She meant to apologize
    lexicon.add_pattern_with_purpose("quasi_meant_to_verb_intrans", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // ABOUT TO (immediate future)
    // =====================================================
    
    // I am about to leave
    lexicon.add_pattern_with_purpose("quasi_am_about_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // The train is about to depart
    lexicon.add_pattern_with_purpose("quasi_is_about_to_verb_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // DUE TO (scheduled future)
    // =====================================================
    
    // The plane is due to arrive
    lexicon.add_pattern_with_purpose("quasi_is_due_to_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // HAVE TO (obligation)
    // =====================================================
    
    // I have to go
    lexicon.add_pattern_with_purpose("quasi_have_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She has to work
    lexicon.add_pattern_with_purpose("quasi_has_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // They had to leave
    lexicon.add_pattern_with_purpose("quasi_had_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // NEED TO (necessity)
    // =====================================================
    
    // I need to rest
    lexicon.add_pattern_with_purpose("quasi_need_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She needs to study
    lexicon.add_pattern_with_purpose("quasi_needs_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // BETTER (had better - advice)
    // =====================================================
    
    // I had better go
    lexicon.add_pattern_with_purpose("quasi_had_better_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She had better apologize
    lexicon.add_pattern_with_purpose("quasi_had_better_verb_intrans", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Contraction: I'd better
    lexicon.add_pattern_with_purpose("quasi_id_better_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // WOULD RATHER (preference)
    // =====================================================
    
    // I would rather stay
    lexicon.add_pattern_with_purpose("quasi_would_rather_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She would rather leave
    lexicon.add_pattern_with_purpose("quasi_would_rather_verb_intrans", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // BE ABLE TO (ability)
    // =====================================================
    
    // I am able to help
    lexicon.add_pattern_with_purpose("quasi_am_able_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She is able to swim
    lexicon.add_pattern_with_purpose("quasi_is_able_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // They were able to finish
    lexicon.add_pattern_with_purpose("quasi_were_able_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose);
}
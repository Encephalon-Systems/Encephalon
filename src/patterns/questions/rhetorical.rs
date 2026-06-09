// patterns/questions/rhetorical.rs - Complete rhetorical question patterns
// These are COMPLETE SENTENCES (questions that don't expect answers)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    let q = PatternPurpose::Question;
    
    // =====================================================
    // WHO KNOWS / WHO CARES (rhetorical)
    // "Who knows?", "Who cares?", "Who would have thought?"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_who_knows", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_who_cares", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_who_would_have_thought", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_who_would_have_known", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast)
    ], q.clone());
    
    // =====================================================
    // WHAT'S THE POINT / WHAT'S THE USE
    // "What's the point?", "What's the use?"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_whats_the_point", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::NounSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_whats_the_use", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::NounSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_whats_the_difference", vec![
        r(WordType::QuestionWord), r(WordType::VerbBe), r(WordType::Determiner),
        r(WordType::NounSg)
    ], q.clone());
    
    // =====================================================
    // SO WHAT / NOW WHAT / THEN WHAT
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_so_what", vec![
        r(WordType::Adverb), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_now_what", vec![
        r(WordType::Adverb), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_then_what", vec![
        r(WordType::Adverb), r(WordType::QuestionWord)
    ], q.clone());
    
    // =====================================================
    // WHY BOTHER / WHY NOT
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_why_bother", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_why_not", vec![
        r(WordType::QuestionWord), r(WordType::Adverb)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_why_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], q.clone());
    
    // =====================================================
    // ISN'T IT / AREN'T THEY (rhetorical tags)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_isnt_it", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_arent_they", vec![
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::PronounSubj)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_wasnt_it", vec![
        r(WordType::VerbBe), r(WordType::Adverb), r(WordType::PronounSg3)
    ], q.clone());
    
    // =====================================================
    // WHAT CAN I SAY / WHAT DO YOU KNOW
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_what_can_i_say", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_what_do_you_know", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_what_do_you_mean", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    // =====================================================
    // HOW SHOULD I KNOW / HOW WOULD I KNOW
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_how_should_i_know", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_how_would_i_know", vec![
        r(WordType::QuestionWord), r(WordType::Auxiliary), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    // =====================================================
    // SINCE WHEN / SAYS WHO
    // =====================================================
    
    lexicon.add_pattern_with_purpose("rhet_since_when", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("rhet_says_who", vec![
        r(WordType::VerbSg), r(WordType::QuestionWord)
    ], q.clone());
}
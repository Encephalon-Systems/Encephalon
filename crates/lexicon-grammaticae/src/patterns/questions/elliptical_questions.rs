// patterns/questions/elliptical_questions.rs - Elliptical question patterns
// "Why not?", "How so?", "Since when?", "Says who?", "What for?"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    let q = PatternPurpose::Question;
    let fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // WHY NOT / HOW SO / SINCE WHEN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_why_not", vec![
        r(WordType::QuestionWord), r(WordType::Adverb)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_how_so", vec![
        r(WordType::QuestionWord), r(WordType::Adverb)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_since_when", vec![
        r(WordType::Preposition), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_what_for", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ], q.clone());
    
    // =====================================================
    // SAYS WHO / ACCORDING TO WHOM
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_says_who", vec![
        r(WordType::VerbSg), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_says_whom", vec![
        r(WordType::VerbSg), r(WordType::PronounObj)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_according_to_whom", vec![
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::PronounObj)
    ], q.clone());
    
    // =====================================================
    // HOW COME (elliptical why question)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_how_come", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_how_come_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_how_come_sg3_verb", vec![
        r(WordType::QuestionWord), r(WordType::VerbPl), r(WordType::PronounSg3),
        r(WordType::VerbSg)
    ], q.clone());
    
    // =====================================================
    // WHAT IF / WHAT ABOUT (suggestions as elliptical questions)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_what_if", vec![
        r(WordType::QuestionWord), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_what_if_pronoun_verb", vec![
        r(WordType::QuestionWord), r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::VerbPl)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_what_about_noun", vec![
        r(WordType::QuestionWord), r(WordType::Preposition), r(WordType::NounSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_what_about_ing", vec![
        r(WordType::QuestionWord), r(WordType::Preposition), r(WordType::VerbIng)
    ], q.clone());
    
    // =====================================================
    // SO WHAT / NOW WHAT / THEN WHAT
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_so_what", vec![
        r(WordType::Adverb), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_now_what", vec![
        r(WordType::Adverb), r(WordType::QuestionWord)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_then_what", vec![
        r(WordType::Adverb), r(WordType::QuestionWord)
    ], q.clone());
    
    // =====================================================
    // WHO KNOWS / WHO CARES (rhetorical-elliptical)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_who_knows", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_who_cares", vec![
        r(WordType::QuestionWord), r(WordType::VerbSg)
    ], q.clone());
    
    // =====================================================
    // AND? / SO? (extreme ellipsis)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ell_q_and", vec![
        r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_so", vec![
        r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("ell_q_then", vec![
        r(WordType::Adverb)
    ], fragment);
}
// patterns/compound_sentences.rs - Compound sentence variations

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // COMPOUND SENTENCES with various conjunctions
    // =====================================================
    
    // I like coffee, and she likes tea
    lexicon.add_pattern_with_purpose("compound_and_sv_sv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounSg)
    ], sentence.clone());
    
    // He studied hard, but he failed the test
    lexicon.add_pattern_with_purpose("compound_but_sv_sv", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // You can stay, or you can leave
    lexicon.add_pattern_with_purpose("compound_or_sv_sv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // I was tired, so I went to bed
    lexicon.add_pattern_with_purpose("compound_so_sv_sv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adjective),
        r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence.clone());
    
    // She must be sick, for she didn't eat
    lexicon.add_pattern_with_purpose("compound_for_sv_sv", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // COMPOUND SENTENCES with different verb tenses
    // =====================================================
    
    // I work hard, and I will succeed
    lexicon.add_pattern_with_purpose("compound_present_and_future", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // She studied yesterday, but she is resting today
    lexicon.add_pattern_with_purpose("compound_past_and_present", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Adverb)
    ], sentence.clone());
    
    // They have finished, so they are leaving now
    lexicon.add_pattern_with_purpose("compound_perfect_and_progressive", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::Adverb)
    ], sentence.clone());
    
    // =====================================================
    // COMPOUND SENTENCES WITH NEGATION
    // =====================================================
    
    // I don't like coffee, but I enjoy tea
    lexicon.add_pattern_with_purpose("compound_neg_but_affirmative", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::NounSg),
        r(WordType::Conjunction),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], sentence.clone());
    
    // He didn't study, so he failed
    lexicon.add_pattern_with_purpose("compound_neg_so_result", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // She never calls, and she never writes
    lexicon.add_pattern_with_purpose("compound_neg_and_neg", vec![
        r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbSg),
        r(WordType::Conjunction),
        r(WordType::PronounSg3), r(WordType::Adverb), r(WordType::VerbSg)
    ], sentence.clone());
    
    // =====================================================
    // COMPOUND SENTENCES with compound subjects
    // =====================================================
    
    // John and Mary went to the store
    lexicon.add_pattern_with_purpose("compound_subject_and", vec![
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Neither John nor Mary was there
    lexicon.add_pattern_with_purpose("compound_subject_neither_nor_sg", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence.clone());
    
    // Either the cat or the dogs are responsible
    lexicon.add_pattern_with_purpose("compound_subject_either_or_pl", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // Both the teacher and the students agree
    lexicon.add_pattern_with_purpose("compound_subject_both_and_pl", vec![
        r(WordType::Determiner), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounPl),
        r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // COMPOUND SENTENCES with compound objects
    // =====================================================
    
    // I bought apples and oranges
    lexicon.add_pattern_with_purpose("compound_object_and", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounPl),
        r(WordType::Conjunction), r(WordType::NounPl)
    ], sentence.clone());
    
    // She needs money, time, and patience
    lexicon.add_pattern_with_purpose("compound_object_serial", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ], sentence.clone());
    
    // He gave me a book and a pen
    lexicon.add_pattern_with_purpose("compound_object_indirect_direct", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // COMPOUND SENTENCES with compound verbs
    // =====================================================
    
    // She sings and dances beautifully
    lexicon.add_pattern_with_purpose("compound_verb_and", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::VerbSg),
        r(WordType::Adverb)
    ], sentence.clone());
    
    // He woke up, got dressed, and left
    lexicon.add_pattern_with_purpose("compound_verb_serial", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::VerbPast)
    ], sentence.clone());
    
    // They ran, jumped, and laughed
    lexicon.add_pattern_with_purpose("compound_verb_three", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::Conjunction), r(WordType::VerbPast)
    ], sentence);
}
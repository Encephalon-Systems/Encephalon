// patterns/corpus_ngrams.rs - Common n-gram patterns from corpus data
// These are COMPLETE SENTENCES and FRAGMENTS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let fragment_purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // COMMON 3-WORD SEQUENCES
    // =====================================================
    
    // as well as
    lexicon.add_pattern_with_purpose("ngram_as_well_as", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction)
    ], fragment_purpose.clone());
    
    // in order to
    lexicon.add_pattern_with_purpose("ngram_in_order_to", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition)
    ], fragment_purpose.clone());
    
    // due to the
    lexicon.add_pattern_with_purpose("ngram_due_to_the", vec![
        r(WordType::Adjective), r(WordType::Preposition), r(WordType::Determiner)
    ], fragment_purpose.clone());
    
    // because of the
    lexicon.add_pattern_with_purpose("ngram_because_of_the", vec![
        r(WordType::Conjunction), r(WordType::Preposition), r(WordType::Determiner)
    ], fragment_purpose.clone());
    
    // =====================================================
    // COMMON 4-WORD SEQUENCES
    // =====================================================
    
    // the fact that the
    lexicon.add_pattern_with_purpose("ngram_fact_that_the", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner)
    ], fragment_purpose.clone());
    
    // at the same time
    lexicon.add_pattern_with_purpose("ngram_at_the_same_time", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // on the other hand
    lexicon.add_pattern_with_purpose("ngram_on_the_other_hand", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // as a result of
    lexicon.add_pattern_with_purpose("ngram_as_a_result_of", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition)
    ], fragment_purpose.clone());
    
    // =====================================================
    // COMMON 5-WORD SEQUENCES
    // =====================================================
    
    // I don't know what to
    lexicon.add_pattern_with_purpose("ngram_i_dont_know_what_to", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::Preposition)
    ], fragment_purpose.clone());
    
    // it is important to note
    lexicon.add_pattern_with_purpose("ngram_important_to_note", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], fragment_purpose.clone());
    
    // there is no doubt that
    lexicon.add_pattern_with_purpose("ngram_no_doubt_that", vec![
        r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::NounSg), r(WordType::Conjunction)
    ], fragment_purpose.clone());
    
    // =====================================================
    // COLLOCATIONS IN SENTENCES
    // =====================================================
    
    // I have no idea
    lexicon.add_pattern_with_purpose("ngram_have_no_idea_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She makes sense
    lexicon.add_pattern_with_purpose("ngram_makes_sense_sentence", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // It doesn't matter
    lexicon.add_pattern_with_purpose("ngram_doesnt_matter", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::NounSg)
    ], sentence_purpose);
}
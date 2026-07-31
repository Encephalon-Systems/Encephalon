// patterns/intensifiers.rs - Intensifier patterns (very, extremely, absolutely, etc.)
// These are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // INTENSIFIERS WITH ADJECTIVES (copular sentences)
    // =====================================================
    
    // It is very good
    lexicon.add_pattern_with_purpose("intens_very_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // She is extremely intelligent
    lexicon.add_pattern_with_purpose("intens_extremely_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It is absolutely amazing
    lexicon.add_pattern_with_purpose("intens_absolutely_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // He is quite tall
    lexicon.add_pattern_with_purpose("intens_quite_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // They are rather busy
    lexicon.add_pattern_with_purpose("intens_rather_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It is pretty good
    lexicon.add_pattern_with_purpose("intens_pretty_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // That is so cool
    lexicon.add_pattern_with_purpose("intens_so_adj", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INTENSIFIERS WITH ADVERBS
    // =====================================================
    
    // She runs very fast
    lexicon.add_pattern_with_purpose("intens_verb_very_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // He works extremely hard
    lexicon.add_pattern_with_purpose("intens_verb_extremely_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // They arrived quite late
    lexicon.add_pattern_with_purpose("intens_verb_quite_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // =====================================================
    // GRADABLE VS NON-GRADABLE INTENSIFIERS
    // =====================================================
    
    // absolutely + non-gradable
    lexicon.add_pattern_with_purpose("intens_absolutely_perfect", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // completely + non-gradable
    lexicon.add_pattern_with_purpose("intens_completely_wrong", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // totally + non-gradable
    lexicon.add_pattern_with_purpose("intens_totally_impossible", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INTENSIFIERS IN COMPARATIVES
    // =====================================================
    
    // It is much better
    lexicon.add_pattern_with_purpose("intens_much_comparative", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // She is far more intelligent
    lexicon.add_pattern_with_purpose("intens_far_more_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It is way too expensive
    lexicon.add_pattern_with_purpose("intens_way_too_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INTENSIFIERS IN NEGATIVE SENTENCES
    // =====================================================
    
    // It is not very good
    lexicon.add_pattern_with_purpose("intens_not_very_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // She is not at all tired
    lexicon.add_pattern_with_purpose("intens_not_at_all_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective)
    ], sentence_purpose);
}
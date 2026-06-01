// patterns/prepositional_phrases.rs - Prepositional phrase patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let fragment = PatternPurpose::Fragment;
    
    // =====================================================
    // PREPOSITIONAL PHRASES AS FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prep_phrase_in_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_on_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_at_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_by_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_for_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_with_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_without_the", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // =====================================================
    // COMPLEX PREPOSITIONAL PHRASES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prep_phrase_in_front_of", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_on_top_of", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_in_spite_of", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("prep_phrase_by_means_of", vec![
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // =====================================================
    // PREPOSITIONAL PHRASES IN SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prep_phrase_subject_verb", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("subject_verb_prep_phrase", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("subject_be_prep_phrase", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());

    // Noun subject (with optional stacked adjectives) + verb + prepositional phrase
    // "The dog runs over the hill." / "The big dog runs over the hill."
    // "The quick brown fox jumps over the fence."
    lexicon.add_pattern_with_purpose("det_adj_noun_sg_verbsg_prep_phrase", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner),
        o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());

    lexicon.add_pattern_with_purpose("det_adj_noun_pl_verbpl_prep_phrase", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner),
        o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());

    lexicon.add_pattern_with_purpose("det_adj_noun_sg_verbpast_prep_phrase", vec![
        r(WordType::Determiner), o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner),
        o(WordType::Adjective), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
}
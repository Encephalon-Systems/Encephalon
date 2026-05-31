// patterns/fixed_expressions.rs - Fixed expressions and discourse markers
// These are typically FRAGMENTS or VALID FRAGMENTS

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let fragment_purpose = PatternPurpose::Fragment;
    let valid_fragment = PatternPurpose::ValidFragment;
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // DISCOURSE MARKERS (sentence-initial)
    // =====================================================
    
    // However, I disagree
    lexicon.add_pattern_with_purpose("fixed_however_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Therefore, we left
    lexicon.add_pattern_with_purpose("fixed_therefore_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Meanwhile, she waited
    lexicon.add_pattern_with_purpose("fixed_meanwhile_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Consequently, they failed
    lexicon.add_pattern_with_purpose("fixed_consequently_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Nevertheless, he continued
    lexicon.add_pattern_with_purpose("fixed_nevertheless_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // DISCOURSE MARKERS (standalone)
    // =====================================================
    
    // First of all
    lexicon.add_pattern_with_purpose("fixed_first_of_all", vec![
        r(WordType::Ordinal), r(WordType::Preposition), r(WordType::Determiner)
    ], valid_fragment.clone());
    
    // In addition
    lexicon.add_pattern_with_purpose("fixed_in_addition", vec![
        r(WordType::Preposition), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // On the other hand
    lexicon.add_pattern_with_purpose("fixed_on_other_hand", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // As a result
    lexicon.add_pattern_with_purpose("fixed_as_result", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // For example
    lexicon.add_pattern_with_purpose("fixed_for_example", vec![
        r(WordType::Preposition), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // In contrast
    lexicon.add_pattern_with_purpose("fixed_in_contrast", vec![
        r(WordType::Preposition), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // POLITE FORMULAS
    // =====================================================
    
    // Excuse me
    lexicon.add_pattern_with_purpose("fixed_excuse_me", vec![
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // I'm sorry
    lexicon.add_pattern_with_purpose("fixed_im_sorry", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // Pardon me
    lexicon.add_pattern_with_purpose("fixed_pardon_me", vec![
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // Bless you
    lexicon.add_pattern_with_purpose("fixed_bless_you", vec![
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // =====================================================
    // RESPONSES AND BACKCHANNELS
    // =====================================================
    
    // I see
    lexicon.add_pattern_with_purpose("fixed_i_see", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // I know
    lexicon.add_pattern_with_purpose("fixed_i_know", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // I understand
    lexicon.add_pattern_with_purpose("fixed_i_understand", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // No problem
    lexicon.add_pattern_with_purpose("fixed_no_problem", vec![
        r(WordType::Adverb), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // No worries
    lexicon.add_pattern_with_purpose("fixed_no_worries", vec![
        r(WordType::Adverb), r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // My pleasure
    lexicon.add_pattern_with_purpose("fixed_my_pleasure", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // AGREEMENT/DISAGREEMENT EXPRESSIONS
    // =====================================================
    
    // I agree
    lexicon.add_pattern_with_purpose("fixed_i_agree", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // I disagree
    lexicon.add_pattern_with_purpose("fixed_i_disagree", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // That's right
    lexicon.add_pattern_with_purpose("fixed_thats_right", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // That's true
    lexicon.add_pattern_with_purpose("fixed_thats_true", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // Exactly
    lexicon.add_pattern_with_purpose("fixed_exactly", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Absolutely
    lexicon.add_pattern_with_purpose("fixed_absolutely", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // =====================================================
    // HESITATION AND FILLERS (already in interjections)
    // Additional ones here
    // =====================================================
    
    // Let me see
    lexicon.add_pattern_with_purpose("fixed_let_me_see", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // Let's see
    lexicon.add_pattern_with_purpose("fixed_lets_see", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // You know
    lexicon.add_pattern_with_purpose("fixed_you_know", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // I mean
    lexicon.add_pattern_with_purpose("fixed_i_mean", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // =====================================================
    // CONGRATULATIONS AND WELL-WISHING
    // =====================================================
    
    // Congratulations
    lexicon.add_pattern_with_purpose("fixed_congratulations", vec![
        r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // Good luck
    lexicon.add_pattern_with_purpose("fixed_good_luck", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // Best wishes
    lexicon.add_pattern_with_purpose("fixed_best_wishes", vec![
        r(WordType::Adjective), r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // Happy birthday
    lexicon.add_pattern_with_purpose("fixed_happy_birthday", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // Merry Christmas
    lexicon.add_pattern_with_purpose("fixed_merry_christmas", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // =====================================================
    // IMPERATIVE POLITE REQUESTS
    // =====================================================
    
    // Please sit down
    lexicon.add_pattern_with_purpose("fixed_please_sit", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Adverb)
    ], fragment_purpose.clone());
    
    // Could you please help
    lexicon.add_pattern_with_purpose("fixed_could_you_please_help", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Would you mind
    lexicon.add_pattern_with_purpose("fixed_would_you_mind", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment_purpose.clone());
    
    // =====================================================
    // COMMON PHRASES WITH "THERE"
    // =====================================================
    
    // There you go
    lexicon.add_pattern_with_purpose("fixed_there_you_go", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // There we are
    lexicon.add_pattern_with_purpose("fixed_there_we_are", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // Here you are
    lexicon.add_pattern_with_purpose("fixed_here_you_are", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // Here we go
    lexicon.add_pattern_with_purpose("fixed_here_we_go", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment);
}
// patterns/conversational_hedges.rs - Hedges and softeners for natural conversation
// "I think so", "I guess so", "Sort of", "Kind of", "Pretty much"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    let fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // PRONOUN + HEDGE + SO/NOT (pro-forms)
    // "I think so", "I hope not", "I doubt it"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_think_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_sg3_think_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_guess_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_hope_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_hope_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_suppose_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_believe_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pronoun_doubt_it", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSg3)
    ], s.clone());
    
    // =====================================================
    // ADVERB HEDGES (fragments)
    // "Sort of", "Kind of", "Pretty much", "More or less"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("hedge_sort_of", vec![
        r(WordType::NounSg), r(WordType::Preposition)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_kind_of", vec![
        r(WordType::NounSg), r(WordType::Preposition)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_pretty_much", vec![
        r(WordType::Adverb), r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_more_or_less", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_a_bit", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_a_little", vec![
        r(WordType::Determiner), r(WordType::Adjective)
    ], fragment.clone());
    
    // =====================================================
    // HEDGES IN SENTENCES
    // "I sort of like it", "It's kind of weird"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("hedge_subj_sort_of_verb_obj", vec![
        r(WordType::PronounSubj), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_it_be_kind_of_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::Adjective)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_subj_be_pretty_much_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Adjective)
    ], s.clone());
    
    // =====================================================
    // MITIGATORS (softening statements)
    // "I'm afraid so", "I'm afraid not"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("hedge_im_afraid_so", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("hedge_im_afraid_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Adverb)
    ], s.clone());
    
    // =====================================================
    // FILLERS AND DISCOURSE SOFTENERS
    // "Well, I think...", "I mean...", "You know..."
    // =====================================================
    
    lexicon.add_pattern_with_purpose("hedge_well_pronoun_think", vec![
        r(WordType::Interjection), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_i_mean", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("hedge_you_know", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment);
}
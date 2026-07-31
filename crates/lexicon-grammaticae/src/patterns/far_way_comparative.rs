// patterns/far_way_comparative.rs - Far/way/much + comparative
// "far better", "way too much", "much more interesting", "a lot faster"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::ValidFragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // FRAGMENTS: INTENSIFIER + COMPARATIVE
    // "far better", "way too much", "much more"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("far_comp_far_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_way_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_much_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_a_lot_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_even_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_still_adj", vec![
        r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    // "far too much", "way too big"
    lexicon.add_pattern_with_purpose("far_comp_far_too_adj", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_way_too_adj", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective)
    ], fragment.clone());
    
    // =====================================================
    // IN SENTENCES: INTENSIFIER + COMPARATIVE + THAN
    // "It is far better than the old one"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("far_comp_sg3_be_far_adj_than_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Determiner),
        r(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_subj_be_way_adj_than_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Determiner),
        r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_det_noun_be_much_adj_than_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // WITH VERBS (not just be)
    // "She runs much faster than him"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("far_comp_subj_verb_much_adv_than_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounObj)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_pronoun_verb_far_adv_than_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Determiner),
        r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // "much more" + NOUN (quantifier)
    // "much more time", "far more people"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("far_comp_much_more_noun", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_far_more_noun_pl", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::NounPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_way_more_noun", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::NounSg)
    ], fragment.clone());
    
    // =====================================================
    // "much less" + NOUN (negative quantifier)
    // "much less time", "far less money"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("far_comp_much_less_noun", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("far_comp_far_less_noun_pl", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::NounPl)
    ], fragment);
}
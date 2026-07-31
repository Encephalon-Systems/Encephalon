// patterns/hedging.rs - Hedging and epistemic modality patterns
// These are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // EPISTEMIC MODALS (degree of certainty)
    // =====================================================
    
    // It might rain
    lexicon.add_pattern_with_purpose("hedge_might_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // It could snow
    lexicon.add_pattern_with_purpose("hedge_could_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She may arrive late
    lexicon.add_pattern_with_purpose("hedge_may_verb_adv", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // He must be tired
    lexicon.add_pattern_with_purpose("hedge_must_be_adj", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // They can't be serious
    lexicon.add_pattern_with_purpose("hedge_cant_be_adj", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // HEDGING ADVERBS (sentence-initial)
    // =====================================================
    
    // Perhaps she is right
    lexicon.add_pattern_with_purpose("hedge_perhaps_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // Maybe we should go
    lexicon.add_pattern_with_purpose("hedge_maybe_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Possibly they forgot
    lexicon.add_pattern_with_purpose("hedge_possibly_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Apparently he left
    lexicon.add_pattern_with_purpose("hedge_apparently_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Presumably she knows
    lexicon.add_pattern_with_purpose("hedge_presumably_sentence", vec![
        r(WordType::Adverb), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // HEDGING PHRASES (I think, I believe, etc.)
    // =====================================================
    
    // I think she is right
    lexicon.add_pattern_with_purpose("hedge_i_think_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // I believe it's true
    lexicon.add_pattern_with_purpose("hedge_i_believe_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // I suppose we should wait
    lexicon.add_pattern_with_purpose("hedge_i_suppose_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // I guess that's fine
    lexicon.add_pattern_with_purpose("hedge_i_guess_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // I feel that we should go
    lexicon.add_pattern_with_purpose("hedge_i_feel_sentence", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // HEDGING WITH "SEEM" / "APPEAR"
    // =====================================================
    
    // She seems tired
    lexicon.add_pattern_with_purpose("hedge_seems_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // It appears to be broken
    lexicon.add_pattern_with_purpose("hedge_appears_to_be_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // They seem to agree
    lexicon.add_pattern_with_purpose("hedge_seem_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // HEDGING WITH "TEND TO"
    // =====================================================
    
    // I tend to agree
    lexicon.add_pattern_with_purpose("hedge_tend_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // She tends to arrive late
    lexicon.add_pattern_with_purpose("hedge_tends_to_verb_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // =====================================================
    // HEDGING ADJECTIVES
    // =====================================================
    
    // It is possible that she left
    lexicon.add_pattern_with_purpose("hedge_possible_that_sentence", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // It is likely to rain
    lexicon.add_pattern_with_purpose("hedge_likely_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // It is unlikely that he comes
    lexicon.add_pattern_with_purpose("hedge_unlikely_that_sentence", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], sentence_purpose.clone());

    // =====================================================
    // MODAL + VERB + ADVERB/ADJECTIVE
    // "He can run fast", "She will work hard", "They should leave now"
    // =====================================================

    lexicon.add_pattern_with_purpose("modal_subj_verb_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_verb_adv", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_subj_verb_adj", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_verb_adj", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_noun_verb_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb)
    ], sentence_purpose.clone());

    // Subject + auxiliary + be + noun/adj + optional adverb ("She will be home soon")
    lexicon.add_pattern_with_purpose("modal_subj_be_noun_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::NounSg), r(WordType::Adverb)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_be_noun_adv", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::NounSg), r(WordType::Adverb)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_subj_be_adj_adv", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Adjective), r(WordType::Adverb)
    ], sentence_purpose.clone());

    lexicon.add_pattern_with_purpose("modal_sg3_be_adj", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbBe),
        r(WordType::Adjective)
    ], sentence_purpose);
}
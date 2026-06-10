// patterns/inverted_conditional.rs - Inverted conditionals without "if"
// "Had I known", "Were she to arrive", "Should you need help"
// These are FRAGMENTS (need a main clause to be complete sentences)

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // HAD + SUBJECT + PAST PARTICIPLE (past perfect inversion)
    // "Had I known", "Had she seen", "Had they arrived"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inv_cond_had_subj_pastpart", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_had_subj_pastpart_obj", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_had_subj_pastpart_adv", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_had_sg3_pastpart", vec![
        r(WordType::VerbPast), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], fragment.clone());
    
    // With "not" negation
    lexicon.add_pattern_with_purpose("inv_cond_had_subj_not_pastpart", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::Adverb),
        r(WordType::VerbPast)
    ], fragment.clone());
    
    // =====================================================
    // WERE + SUBJECT + TO + VERB (future less real inversion)
    // "Were she to arrive", "Were they to come"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inv_cond_were_subj_to_verb", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Preposition),
        r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_were_sg3_to_verb", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Preposition),
        r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_were_subj_to_verb_obj", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // "Were it not for" construction
    lexicon.add_pattern_with_purpose("inv_cond_were_it_not_for_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_were_it_not_for_pronoun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::PronounObj)
    ], fragment.clone());
    
    // =====================================================
    // SHOULD + SUBJECT + VERB (inverted first conditional)
    // "Should you need help", "Should he call"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inv_cond_should_subj_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_should_sg3_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_should_subj_verb_obj", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_should_subj_verb_adv", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Adverb)
    ], fragment.clone());
    
    // =====================================================
    // COMPLETE SENTENCES with inverted conditional + main clause
    // "Had I known, I would have acted"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inv_cond_had_subj_pastpart_subj_modal_have_pastpart", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::VerbPast)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_were_subj_to_verb_subj_modal_verb", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Preposition),
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::Auxiliary),
        r(WordType::VerbPl)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("inv_cond_should_subj_verb_subj_modal_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());

    // "Should you need help call me." — the bare object ("help") and the
    // imperative verb ("call") both resolve to VerbPl, so the as-resolved
    // sequence is listed alongside the noun-object reading.
    lexicon.add_pattern_with_purpose("inv_cond_should_subj_verb_verb_verb_obj", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbPl), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    lexicon.add_pattern_with_purpose("inv_cond_should_subj_verb_noun_verb_obj", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::NounSg), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence.clone());
    
    // With main clause containing "then"
    lexicon.add_pattern_with_purpose("inv_cond_had_subj_pastpart_then_subj_modal_have", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Auxiliary),
        r(WordType::VerbPl), r(WordType::VerbPast)
    ], sentence);
}
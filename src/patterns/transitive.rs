// patterns/transitive.rs - Subject-Verb-Object patterns
// FIXED: All patterns require proper subject, verb, and object with determiners

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // CORRECT TRANSITIVE PATTERNS - Complete sentences
    // All require: Subject + Verb + Object (with proper determiners)
    // =====================================================
    
    // Pronoun subject + verb + noun object (with determiner)
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // 3rd person pronoun + singular verb + noun object (with determiner)
    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Determiner + noun subject + verb + object (with determiner)
    lexicon.add_pattern_with_purpose("trans_det_noun_sg_verbsg_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_det_noun_pl_verbpl_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Adjective + noun subject + verb + object
    lexicon.add_pattern_with_purpose("trans_adj_noun_sg_verbsg_det_noun", vec![
        r(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Pronoun subject + verb + pronoun object
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    // Past tense
    lexicon.add_pattern_with_purpose("trans_past_pronoun_verbpast_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_past_sg3_verbpast_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_past_det_noun_sg_verbpast_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // With adverb
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_adv_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // DITRANSITIVE (Subject + Verb + Object + Object)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbpl_pronoun_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("ditrans_sg3_verbsg_pronoun_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // PREPOSITIONAL VERBS (Subject + Verb + Preposition + Object)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("prep_verb_pronoun_verbpl_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prep_verb_sg3_verbsg_prep_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
}
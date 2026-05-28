// patterns/medical.rs - Medical domain specific patterns
// FIXED: Only complete medical sentences

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // MEDICAL SENTENCES - COMPLETE SENTENCES
    // =====================================================
    
    // Medical subject-verb-object
    lexicon.add_pattern_with_purpose("med_noun_sg_verbsg_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("med_noun_pl_verbpl_noun", vec![
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Medical with modal
    lexicon.add_pattern_with_purpose("med_sg3_aux_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("med_pronoun_aux_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Symptom description (I have a headache)
    lexicon.add_pattern_with_purpose("med_have_symptom", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("med_has_symptom", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Pain location (My head hurts)
    lexicon.add_pattern_with_purpose("med_poss_noun_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // Prescription/treatment
    lexicon.add_pattern_with_purpose("med_need_medication", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Medical negation
    lexicon.add_pattern_with_purpose("med_neg_no_symptom", vec![
        r(WordType::Adverb), r(WordType::NounSg)
    ], PatternPurpose::Fragment);  // Fragment - no verb
    
    // =====================================================
    // REMOVED: Incomplete medical patterns (fragments)
    // REMOVED: Medical questions (handled in questions module)
    // =====================================================
}
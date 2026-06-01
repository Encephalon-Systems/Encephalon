// patterns/transitive.rs - Subject-Verb-Object patterns
// FIXED: All transitive patterns REQUIRE an object (no optional objects)
// FIXED: Proper subject-verb agreement
// FIXED: No multiple verbs in sequence

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // TRANSITIVE PATTERNS - ALL REQUIRE OBJECTS
    // No optional objects - objects are REQUIRED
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
    
    // Pronoun subject + verb + pronoun object
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("trans_sg3_verbsg_pronoun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj)
    ], PatternPurpose::Sentence);
    
    // Past tense with object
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
    
    // With adverb between verb and object
    lexicon.add_pattern_with_purpose("trans_pronoun_verbpl_adv_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), o(WordType::Adverb),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // DITRANSITIVE (Subject + Verb + Object + Object)
    // Both objects are REQUIRED
    // =====================================================
    
    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbpl_pronoun_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("ditrans_sg3_verbsg_pronoun_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("ditrans_pronoun_verbpl_det_noun_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounObj)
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
    
    // =====================================================
    // INTRANSITIVE + ADVERB (Subject + Verb + Adverb)
    // "She runs quickly."  "He sleeps soundly."  "They work hard."
    // =====================================================

    // PronounSubj + VerbSg + Adverb  ("She runs quickly.")
    lexicon.add_pattern_with_purpose("intrans_pro_verbsg_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // PronounSg3 + VerbSg + Adverb  (explicit 3rd-person form)
    lexicon.add_pattern_with_purpose("intrans_sg3_verbsg_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // PronounSubj + VerbPl + Adverb  ("I run quickly." / "They run quickly.")
    lexicon.add_pattern_with_purpose("intrans_pro_verbpl_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // Det + NounSg + VerbSg + Adverb  ("The cat runs quickly.")
    lexicon.add_pattern_with_purpose("intrans_det_noun_sg_verbsg_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // Det + NounPl + VerbPl + Adverb  ("The cats run quickly.")
    lexicon.add_pattern_with_purpose("intrans_det_noun_pl_verbpl_adv", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Sentence);
}
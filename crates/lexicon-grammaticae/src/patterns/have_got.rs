// patterns/have_got.rs - "have got" constructions (informal/colloquial)
// "I've got a car", "She's got to go", "They've got no choice"

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    let q = PatternPurpose::Question;
    
    // =====================================================
    // HAVE GOT (possession) - contracted forms
    // =====================================================
    
    lexicon.add_pattern_with_purpose("havegot_pronoun_ve_got_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_sg3_s_got_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_pronoun_ve_got_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::NounPl)
    ], s.clone());
    
    // Uncontracted forms
    lexicon.add_pattern_with_purpose("havegot_pronoun_have_got_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_sg3_has_got_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], s.clone());
    
    // Negative forms
    lexicon.add_pattern_with_purpose("havegot_pronoun_havent_got_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_sg3_hasnt_got_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], s.clone());
    
    // Question forms
    lexicon.add_pattern_with_purpose("havegot_q_have_pronoun_got_det_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], q.clone());
    
    lexicon.add_pattern_with_purpose("havegot_q_has_pronoun_got_det_noun", vec![
        r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg)
    ], q.clone());
    
    // =====================================================
    // HAVE GOT TO (obligation)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("havegot_pronoun_ve_got_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_sg3_s_got_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_pronoun_ve_got_to_verb_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Determiner),
        r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_pronoun_havent_got_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbPl)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_q_have_pronoun_got_to_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], q.clone());
    
    // =====================================================
    // WITH NOUN SUBJECTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("havegot_det_noun_has_got_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::Adjective),
        r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("havegot_det_noun_pl_have_got_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], s);
}
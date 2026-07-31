// patterns/absolute_constructions.rs - Nominative absolute constructions
// "His work finished, he went home", "The weather being nice, we went outside"
// "Her heart pounding, she opened the door"
// All are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    
    // =====================================================
    // NOUN + PAST PARTICIPLE ABSOLUTE
    // "His work finished, he went home"
    // "The battle won, the soldiers celebrated"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("abs_noun_pastpart_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_pastpart_subj_vpast_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_pastpart_subj_vpast_obj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner),
        r(WordType::NounSg)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_pl_pastpart_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    // No determiner on absolute noun
    lexicon.add_pattern_with_purpose("abs_bare_noun_pastpart_subj_vpast", vec![
        r(WordType::NounSg), r(WordType::VerbPast), r(WordType::PronounSubj),
        r(WordType::VerbPast)
    ], s.clone());
    
    // =====================================================
    // NOUN + PRESENT PARTICIPLE ABSOLUTE
    // "Her heart pounding, she opened the door"
    // "The sun setting, we headed home"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("abs_noun_ving_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_ving_prep_noun_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_ving_adv_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_ving_obj_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj),
        r(WordType::VerbPast)
    ], s.clone());
    
    // =====================================================
    // NOUN + ADJECTIVE ABSOLUTE
    // "His face pale, he entered the room"
    // "The door open, we walked in"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("abs_noun_adj_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_adj_adv_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Adjective),
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    // =====================================================
    // NOUN + PREPOSITIONAL PHRASE ABSOLUTE
    // "His hands in his pockets, he walked away"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("abs_noun_prep_det_noun_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::PronounSubj),
        r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_noun_prep_noun_subj_vpast", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition),
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    // =====================================================
    // WITH + NOUN + PARTICIPLE (augmented absolute)
    // "With the work done, she relaxed"
    // "With everyone watching, he froze"
    // =====================================================
    
    lexicon.add_pattern_with_purpose("abs_with_det_noun_pastpart_subj_vpast", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_with_det_noun_ving_subj_vpast", vec![
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbIng), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s.clone());
    
    lexicon.add_pattern_with_purpose("abs_with_pronoun_ving_subj_vpast", vec![
        r(WordType::Preposition), r(WordType::PronounObj), r(WordType::VerbIng),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], s);
}
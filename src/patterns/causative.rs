// patterns/causative.rs - Causative structures (have/get something done)
// All causative patterns are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // HAVE SOMETHING DONE (causative passive)
    // =====================================================
    
    // I have my car washed
    lexicon.add_pattern_with_purpose("caus_have_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // She has her hair cut
    lexicon.add_pattern_with_purpose("caus_has_obj_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // They had the house painted
    lexicon.add_pattern_with_purpose("caus_had_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // We will have the work done
    lexicon.add_pattern_with_purpose("caus_will_have_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // GET SOMETHING DONE
    lexicon.add_pattern_with_purpose("caus_get_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // She gets her nails done
    lexicon.add_pattern_with_purpose("caus_gets_obj_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast)
    ], sentence.clone());
    
    // They got the car fixed
    lexicon.add_pattern_with_purpose("caus_got_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // GET SOMEONE TO DO SOMETHING
    lexicon.add_pattern_with_purpose("caus_get_someone_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::Preposition), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She gets him to help
    lexicon.add_pattern_with_purpose("caus_gets_someone_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::PronounObj), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // HAVE SOMEONE DO SOMETHING
    lexicon.add_pattern_with_purpose("caus_have_someone_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She has her assistant call
    lexicon.add_pattern_with_purpose("caus_has_someone_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl)
    ], sentence.clone());
    
    // MAKE SOMEONE DO SOMETHING
    lexicon.add_pattern_with_purpose("caus_make_someone_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // The boss made me work
    lexicon.add_pattern_with_purpose("caus_made_someone_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::PronounObj), r(WordType::VerbPl), o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // LET SOMEONE DO SOMETHING
    lexicon.add_pattern_with_purpose("caus_let_someone_verb", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence.clone());
    
    // She let me go
    lexicon.add_pattern_with_purpose("caus_let_past_someone_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // HELP SOMEONE (TO) DO SOMETHING
    lexicon.add_pattern_with_purpose("caus_help_someone_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::NounSg)
    ], sentence);
}
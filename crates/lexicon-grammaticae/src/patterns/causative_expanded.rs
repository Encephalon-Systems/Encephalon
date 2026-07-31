// patterns/causative_expanded.rs - Expanded causative patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // HAVE + object + past participle (causative)
    lexicon.add_pattern_with_purpose("caus_have_obj_pastpart_by", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // GET + object + past participle
    lexicon.add_pattern_with_purpose("caus_get_obj_pastpart_by", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // HAVE + someone + do something
    lexicon.add_pattern_with_purpose("caus_have_someone_do_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // MAKE + someone + do something
    lexicon.add_pattern_with_purpose("caus_make_someone_do_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // LET + someone + do something
    lexicon.add_pattern_with_purpose("caus_let_someone_do_obj", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // HELP + someone (to) do something
    lexicon.add_pattern_with_purpose("caus_help_someone_do_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounObj), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Past tense causative
    lexicon.add_pattern_with_purpose("caus_past_had_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Future tense causative
    lexicon.add_pattern_with_purpose("caus_future_will_have_obj_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
}
// patterns/errors/perfect_tense.rs - Perfect tense errors (priority 100)

use crate::lexicon::{Lexicon, WordType};
use super::super::r;

pub fn load(lexicon: &mut Lexicon) {
    // "I have knew" → should be "I have known"
    lexicon.add_pattern_with_priority("error_perfect_past_not_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have went" → should be "I have gone"
    lexicon.add_pattern_with_priority("error_perfect_went_not_gone", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have saw" → should be "I have seen"
    lexicon.add_pattern_with_priority("error_perfect_saw_not_seen", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have ran" → should be "I have run"
    lexicon.add_pattern_with_priority("error_perfect_ran_not_run", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have began" → should be "I have begun"
    lexicon.add_pattern_with_priority("error_perfect_began_not_begun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have drank" → should be "I have drunk"
    lexicon.add_pattern_with_priority("error_perfect_drank_not_drunk", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have ate" → should be "I have eaten"
    lexicon.add_pattern_with_priority("error_perfect_ate_not_eaten", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have spoke" → should be "I have spoken"
    lexicon.add_pattern_with_priority("error_perfect_spoke_not_spoken", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have wrote" → should be "I have written"
    lexicon.add_pattern_with_priority("error_perfect_wrote_not_written", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have took" → should be "I have taken"
    lexicon.add_pattern_with_priority("error_perfect_took_not_taken", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have broke" → should be "I have broken"
    lexicon.add_pattern_with_priority("error_perfect_broke_not_broken", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have chose" → should be "I have chosen"
    lexicon.add_pattern_with_priority("error_perfect_chose_not_chosen", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have froze" → should be "I have frozen"
    lexicon.add_pattern_with_priority("error_perfect_froze_not_frozen", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have shook" → should be "I have shaken"
    lexicon.add_pattern_with_priority("error_perfect_shook_not_shaken", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
    
    // "I have stole" → should be "I have stolen"
    lexicon.add_pattern_with_priority("error_perfect_stole_not_stolen", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], 100);
}
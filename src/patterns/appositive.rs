// patterns/appositive.rs - Appositive patterns

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Noun , noun , (restrictive appositive)
    lexicon.add_pattern_slots("appositive_noun_noun", vec![r(WordType::NounSg), r(WordType::NounSg)]);
    
    // Noun , determiner noun , (e.g., "My brother, the doctor")
    lexicon.add_pattern_slots("appositive_noun_det_noun", vec![r(WordType::NounSg), r(WordType::Determiner), r(WordType::NounSg)]);
    
    // Noun , determiner adjective noun , (e.g., "John, a great man")
    lexicon.add_pattern_slots("appositive_noun_det_adj_noun", vec![r(WordType::NounSg), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)]);
    
    // Pronoun , noun phrase , (e.g., "We, the people")
    lexicon.add_pattern_slots("appositive_pronoun_np", vec![r(WordType::PronounSubj), r(WordType::Determiner), r(WordType::NounPl)]);
    
    // Noun , proper noun , (e.g., "the capital, London")
    lexicon.add_pattern_slots("appositive_noun_proper", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::NounSg)]);
    
    // Appositive in subject position
    lexicon.add_pattern_slots("appositive_subj_verb", vec![r(WordType::NounSg), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)]);
    
    // Appositive in object position
    lexicon.add_pattern_slots("appositive_obj_verb_noun", vec![r(WordType::VerbPl), r(WordType::NounSg), r(WordType::Determiner), r(WordType::NounSg)]);
    
    // Non-restrictive appositive with commas
    lexicon.add_pattern_slots("appositive_non_restrictive", vec![r(WordType::NounSg), r(WordType::NounSg), r(WordType::VerbSg)]);
}
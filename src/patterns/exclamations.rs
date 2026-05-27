// patterns/exclamations.rs - Exclamation patterns

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // What + noun phrase
    lexicon.add_pattern_slots("excl_what_np", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("excl_what_adj_np", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("excl_what_np_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("excl_what_adj_np_pl", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)]);
    
    // What + noun phrase + subject + verb
    lexicon.add_pattern_slots("excl_what_np_subj_verb", vec![r(WordType::Determiner), r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbPl)]);
    
    // How + adjective
    lexicon.add_pattern_slots("excl_how_adj", vec![r(WordType::Adverb), r(WordType::Adjective)]);
    
    // How + adjective + subject + verb
    lexicon.add_pattern_slots("excl_how_adj_subj_verb", vec![r(WordType::Adverb), r(WordType::Adjective), r(WordType::PronounSubj), r(WordType::VerbBe)]);
    
    // How + adverb
    lexicon.add_pattern_slots("excl_how_adv", vec![r(WordType::Adverb), r(WordType::Adverb)]);
    
    // Such + noun phrase
    lexicon.add_pattern_slots("excl_such_np", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("excl_such_adj_np", vec![r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)]);
    
    // So + adjective
    lexicon.add_pattern_slots("excl_so_adj", vec![r(WordType::Adverb), r(WordType::Adjective)]);
    
    // So + adverb
    lexicon.add_pattern_slots("excl_so_adv", vec![r(WordType::Adverb), r(WordType::Adverb)]);
    
    // Too + adjective
    lexicon.add_pattern_slots("excl_too_adj", vec![r(WordType::Adverb), r(WordType::Adjective)]);
}
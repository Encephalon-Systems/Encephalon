// patterns/correlative.rs - Correlative conjunction patterns

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Both...and
    lexicon.add_pattern_slots("corr_both_and_nouns", vec![r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("corr_both_and_noun_phrases", vec![r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("corr_both_and_adjectives", vec![r(WordType::Conjunction), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)]);
    
    // Either...or
    lexicon.add_pattern_slots("corr_either_or_nouns", vec![r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("corr_either_or_noun_phrases", vec![r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("corr_either_or_verbs", vec![r(WordType::Conjunction), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    
    // Neither...nor
    lexicon.add_pattern_slots("corr_neither_nor_nouns", vec![r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("corr_neither_nor_noun_phrases", vec![r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)]);
    
    // Not only...but also
    lexicon.add_pattern_slots("corr_not_only_but_also_nouns", vec![r(WordType::Adverb), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("corr_not_only_but_also_adjectives", vec![r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adjective)]);
    lexicon.add_pattern_slots("corr_not_only_but_also_verbs", vec![r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::Adverb), r(WordType::VerbPl)]);
    
    // Whether...or
    lexicon.add_pattern_slots("corr_whether_or", vec![r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::VerbPl)]);
    
    // As...as (comparative correlative)
    lexicon.add_pattern_slots("corr_as_adj_as", vec![r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction)]);
    lexicon.add_pattern_slots("corr_as_much_as", vec![r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction)]);
}
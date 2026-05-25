// patterns/copular.rs - Be-verb patterns (subject + be + complement)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Short copular (subject + be - no complement)
    lexicon.add_pattern_slots("copula_i_am", vec![r(WordType::PronounSubj), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("copula_sg3_is", vec![r(WordType::PronounSg3), r(WordType::VerbBe)]);
    lexicon.add_pattern_slots("copula_pronoun_are", vec![r(WordType::PronounSubj), r(WordType::VerbPl)]);
    lexicon.add_pattern_slots("copula_noun_sg_is", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbBe)
    ]);
    lexicon.add_pattern_slots("copula_noun_pl_are", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl)
    ]);
    
    // Longer copular (subject + be + complement)
    // I am + noun/adj
    lexicon.add_pattern_slots("copula_i_am_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("copula_i_am_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // He/She/It is + noun/adj
    lexicon.add_pattern_slots("copula_sg3_is_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("copula_sg3_is_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // You/We/They are + noun/adj
    lexicon.add_pattern_slots("copula_pronoun_are_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("copula_pronoun_are_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // Noun is + noun/adj
    lexicon.add_pattern_slots("copula_noun_sg_is_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("copula_noun_sg_is_adj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // Plural noun are + noun/adj
    lexicon.add_pattern_slots("copula_noun_pl_are_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("copula_noun_pl_are_adj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adjective)
    ]);
    
    // With adverbs
    lexicon.add_pattern_slots("copula_noun_sg_is_adv", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("copula_pronoun_are_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // Demonstrative copular
    lexicon.add_pattern_slots("copula_demo_is_adv", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("copula_demo_is_adj", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    lexicon.add_pattern_slots("copula_demo_is_noun", vec![
        r(WordType::Determiner), r(WordType::VerbBe),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("copula_demo_are_adv", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("copula_demo_are_adj", vec![
        r(WordType::Determiner), r(WordType::VerbPl), r(WordType::Adjective)
    ]);
}
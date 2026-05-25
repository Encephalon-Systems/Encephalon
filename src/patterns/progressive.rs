// patterns/progressive.rs - Progressive/continuous patterns (be + verb-ing)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Basic progressive (Subject + Be + VerbIng)
    lexicon.add_pattern_slots("prog_i_am_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_sg3_is_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_pronoun_are_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_noun_sg_is_ing", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_noun_pl_are_ing", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::VerbIng), o(WordType::Adverb)
    ]);
    
    // Progressive with object
    lexicon.add_pattern_slots("prog_i_am_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_sg3_is_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    
    // Progressive with pronoun object
    lexicon.add_pattern_slots("prog_sg3_is_ing_pronoun_obj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::PronounObj), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_pronoun_obj", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::PronounObj), o(WordType::Adverb)
    ]);
    
    // Progressive with possessive object
    lexicon.add_pattern_slots("prog_sg3_is_ing_poss_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_poss_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    
    // Progressive with prepositional phrase
    lexicon.add_pattern_slots("prog_sg3_is_ing_prep_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("prog_noun_sg_is_ing_prep_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    
    // Progressive with adverb
    lexicon.add_pattern_slots("prog_sg3_is_adv_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Past progressive
    lexicon.add_pattern_slots("past_prog_sg3_was_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("past_prog_pronoun_were_ing_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("past_prog_noun_sg_was_ing_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    
    // Progressive questions
    lexicon.add_pattern_slots("q_prog_is_sg3_ing_noun", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("q_prog_are_pronoun_ing_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("q_prog_is_noun_sg_ing_noun", vec![
        r(WordType::VerbBe), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbIng), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Past progressive questions
    lexicon.add_pattern_slots("q_past_prog_was_sg3_ing", vec![
        r(WordType::VerbBe), r(WordType::PronounSg3), r(WordType::VerbIng)
    ]);
    lexicon.add_pattern_slots("q_past_prog_were_pronoun_ing", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbIng)
    ]);
}
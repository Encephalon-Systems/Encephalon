// patterns/negation.rs - Negation patterns (not, n't contractions)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Negation copular
    lexicon.add_pattern_slots("neg_copula_i_am_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_copula_i_am_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    lexicon.add_pattern_slots("neg_copula_i_am_not_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("neg_copula_sg3_is_not", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // Negation with possessive nouns
    lexicon.add_pattern_slots("neg_copula_poss_noun_sg_is_not", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_copula_poss_noun_sg_is_not_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective)
    ]);
    lexicon.add_pattern_slots("neg_copula_poss_noun_pl_are_not", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // Negation with proper names
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not_adj", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // Negation simple present (do/does not)
    lexicon.add_pattern_slots("neg_present_pronoun_do_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("neg_present_sg3_does_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("neg_present_noun_sg_does_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("neg_present_noun_pl_do_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // Negation past (did not)
    lexicon.add_pattern_slots("neg_past_pronoun_did_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("neg_past_sg3_did_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Negation modal
    lexicon.add_pattern_slots("neg_modal_sg3_aux_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("neg_modal_pronoun_aux_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("neg_modal_noun_sg_aux_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // Contractions (isn't, aren't, wasn't, weren't)
    lexicon.add_pattern_slots("neg_cont_sg3_isnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_cont_pronoun_arent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_cont_past_sg3_wasnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("neg_cont_past_pronoun_werent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // Negation progressive
    lexicon.add_pattern_slots("neg_prog_i_am_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng)
    ]);
    lexicon.add_pattern_slots("neg_prog_sg3_is_not_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
}
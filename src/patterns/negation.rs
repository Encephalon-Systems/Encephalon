// patterns/negation.rs - Negation patterns (not, n't contractions)

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // NEGATION COPULAR (be + not)
    // =====================================================
    
    // I am not
    lexicon.add_pattern_slots("neg_copula_i_am_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    
    // I am not + adjective
    lexicon.add_pattern_slots("neg_copula_i_am_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // I am not + noun
    lexicon.add_pattern_slots("neg_copula_i_am_not_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // He/She/It is not
    lexicon.add_pattern_slots("neg_copula_sg3_is_not", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    
    // He/She/It is not + adjective
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // He/She/It is not + noun
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // You/We/They are not
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // You/We/They are not + adjective
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // You/We/They are not + noun
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // NEGATION WITH POSSESSIVE NOUNS
    // =====================================================
    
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
    
    // =====================================================
    // NEGATION WITH PROPER NAMES
    // =====================================================
    
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    
    lexicon.add_pattern_slots("neg_copula_name_sg_is_not_adj", vec![
        r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // =====================================================
    // NEGATION SIMPLE PRESENT (do/does not)
    // =====================================================
    
    // I/You/We/They do not + verb
    lexicon.add_pattern_slots("neg_present_pronoun_do_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // I/You/We/They do not + verb + noun
    lexicon.add_pattern_slots("neg_present_pronoun_do_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // He/She/It does not + verb
    lexicon.add_pattern_slots("neg_present_sg3_does_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // He/She/It does not + verb + noun
    lexicon.add_pattern_slots("neg_present_sg3_does_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Singular noun does not + verb
    lexicon.add_pattern_slots("neg_present_noun_sg_does_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // Plural noun do not + verb
    lexicon.add_pattern_slots("neg_present_noun_pl_do_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // NEGATION PAST (did not)
    // =====================================================
    
    // I/You/He/She/It/We/They did not + verb
    lexicon.add_pattern_slots("neg_past_pronoun_did_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    lexicon.add_pattern_slots("neg_past_pronoun_did_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    lexicon.add_pattern_slots("neg_past_sg3_did_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Singular noun did not + verb
    lexicon.add_pattern_slots("neg_past_noun_sg_did_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // NEGATION MODAL
    // =====================================================
    
    // Pronoun + modal + not + verb
    lexicon.add_pattern_slots("neg_modal_pronoun_aux_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // He/She/It + modal + not + verb
    lexicon.add_pattern_slots("neg_modal_sg3_aux_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // Noun + modal + not + verb
    lexicon.add_pattern_slots("neg_modal_noun_sg_aux_not_verb", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // Modal + not + verb (short form)
    lexicon.add_pattern_slots("neg_modal_aux_not_verb", vec![
        r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // CONTRACTIONS (isn't, aren't, wasn't, weren't)
    // =====================================================
    
    // He/She/It isn't
    lexicon.add_pattern_slots("neg_cont_sg3_isnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    
    // He/She/It isn't + adjective
    lexicon.add_pattern_slots("neg_cont_sg3_isnt_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ]);
    
    // You/We/They aren't
    lexicon.add_pattern_slots("neg_cont_pronoun_arent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // He/She/It wasn't
    lexicon.add_pattern_slots("neg_cont_past_sg3_wasnt", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ]);
    
    // You/We/They weren't
    lexicon.add_pattern_slots("neg_cont_past_pronoun_werent", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ]);
    
    // =====================================================
    // DO CONTRACTIONS (don't, doesn't, didn't)
    // =====================================================
    
    // I/You/We/They don't + verb
    lexicon.add_pattern_slots("neg_cont_dont_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // He/She/It doesn't + verb
    lexicon.add_pattern_slots("neg_cont_doesnt_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // I/You/He/She/It/We/They didn't + verb
    lexicon.add_pattern_slots("neg_cont_didnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // MODAL CONTRACTIONS (can't, won't, shouldn't, etc.)
    // =====================================================
    
    // I/You/We/They can't + verb
    lexicon.add_pattern_slots("neg_cont_cant_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // I/You/We/They won't + verb
    lexicon.add_pattern_slots("neg_cont_wont_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // I/You/We/They shouldn't + verb
    lexicon.add_pattern_slots("neg_cont_shouldnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // I/You/We/They wouldn't + verb
    lexicon.add_pattern_slots("neg_cont_wouldnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // I/You/We/They couldn't + verb
    lexicon.add_pattern_slots("neg_cont_couldnt_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ]);
    
    // =====================================================
    // NEGATION PROGRESSIVE
    // =====================================================
    
    // I am not + -ing
    lexicon.add_pattern_slots("neg_prog_i_am_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng)
    ]);
    
    // He/She/It is not + -ing + noun
    lexicon.add_pattern_slots("neg_prog_sg3_is_not_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // You/We/They are not + -ing
    lexicon.add_pattern_slots("neg_prog_pronoun_are_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbIng)
    ]);
    
    // =====================================================
    // NEGATION WITH INFINITIVE (I am not to be)
    // =====================================================
    
    // I am not + to + verb
    lexicon.add_pattern_slots("neg_copula_i_am_not_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // I am not + to + be + adjective
    lexicon.add_pattern_slots("neg_copula_i_am_not_to_be_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // He/She/It is not + to + verb
    lexicon.add_pattern_slots("neg_copula_sg3_is_not_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
    
    // You are not + to + verb
    lexicon.add_pattern_slots("neg_copula_pronoun_are_not_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Preposition), r(WordType::VerbPl)
    ]);
}
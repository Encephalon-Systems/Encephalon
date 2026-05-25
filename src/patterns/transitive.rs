// patterns/transitive.rs - Subject-Verb-Object patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Basic SV (intransitive)
    lexicon.add_pattern_slots("sv_noun_sg_verbsg", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("sv_noun_pl_verbpl", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("sv_sg3_verbsg", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("sv_pronoun_verbpl", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl), o(WordType::Adverb)
    ]);
    
    // Transitive (SVO) present tense
    lexicon.add_pattern_slots("trans_sg3_verbsg_noun", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("trans_pronoun_verbpl_noun", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("trans_noun_sg_verbsg_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("trans_noun_pl_verbpl_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
    
    // Transitive with pronoun object
    lexicon.add_pattern_slots("trans_sg3_verbsg_pronoun", vec![
        r(WordType::PronounSg3), o(WordType::Adverb), r(WordType::VerbSg), r(WordType::PronounObj)
    ]);
    lexicon.add_pattern_slots("trans_pronoun_verbpl_pronoun", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounObj)
    ]);
    lexicon.add_pattern_slots("trans_noun_sg_verbsg_pronoun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::PronounObj)
    ]);
    
    // Past tense transitive
    lexicon.add_pattern_slots("past_trans_pronoun_verbpast_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("past_trans_sg3_verbpast_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("past_trans_pronoun_verbpast_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj)
    ]);
    
    // Past with did auxiliary
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl)
    ]);
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("past_aux_pronoun_did_verb_pronoun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPl), r(WordType::PronounObj)
    ]);
    
    // Ditransitive (Subject + Verb + Object + Object)
    lexicon.add_pattern_slots("ditrans_pronoun_verbpl_pronoun_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("ditrans_sg3_verbsg_pronoun_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::PronounObj),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Prepositional verbs
    lexicon.add_pattern_slots("prep_pronoun_verbpl_prep_noun", vec![
        r(WordType::PronounSubj), o(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Preposition), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg), o(WordType::Adverb)
    ]);
}
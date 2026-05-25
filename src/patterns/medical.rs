// patterns/medical.rs - Medical domain specific patterns

use crate::lexicon::{Lexicon, WordType};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // Medical subject-verb-object
    lexicon.add_pattern_slots("med_noun_sg_verbsg_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("med_noun_pl_verbpl_noun", vec![
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Medical with modal
    lexicon.add_pattern_slots("med_sg3_aux_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("med_pronoun_aux_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Medical with preposition
    lexicon.add_pattern_slots("med_noun_sg_verbsg_prep_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Symptom description (I have a headache)
    lexicon.add_pattern_slots("med_have_symptom", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("med_has_symptom", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    
    // Pain location (My head hurts)
    lexicon.add_pattern_slots("med_poss_noun_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ]);
    
    // Prescription/treatment
    lexicon.add_pattern_slots("med_need_medication", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ]);
    
    // Medical questions
    lexicon.add_pattern_slots("med_q_do_pronoun_have_noun", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("med_q_does_sg3_have_noun", vec![
        r(WordType::VerbSg), r(WordType::PronounSg3), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("med_q_what_is_wrong", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Adjective)
    ]);
    
    // Medical negation
    lexicon.add_pattern_slots("med_neg_no_symptom", vec![
        r(WordType::Adverb), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("med_neg_dont_have_symptom", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ]);
}
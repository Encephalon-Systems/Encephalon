// patterns/ellipsis.rs - Ellipsis patterns

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // VERB PHRASE ELLIPSIS
    // =====================================================
    
    // Subject + auxiliary + ... and + subject + auxiliary (e.g., "I can run faster than she can")
    lexicon.add_pattern_slots("ellipsis_vp_than_aux", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary)
    ]);
    
    // Subject + verb + ... and + subject + auxiliary (e.g., "John likes coffee and Mary does")
    lexicon.add_pattern_slots("ellipsis_vp_and_aux", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Auxiliary)
    ]);
    
    // Subject + verb + ... but + subject + auxiliary + not
    lexicon.add_pattern_slots("ellipsis_vp_but_aux_not", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Auxiliary), r(WordType::Adverb)
    ]);
    
    // =====================================================
    // NOUN PHRASE ELLIPSIS
    // =====================================================
    
    // Determiner + adjective + noun + and + determiner (e.g., "the red wine and the white")
    lexicon.add_pattern_slots("ellipsis_np_and_det", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Determiner)
    ]);
    
    // Determiner + noun + than + determiner (e.g., "more wine than water")
    lexicon.add_pattern_slots("ellipsis_np_than_det", vec![
        r(WordType::Adjective), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // Comparative + noun + than + noun (ellipsis)
    lexicon.add_pattern_slots("ellipsis_comparative_np", vec![
        r(WordType::Adjective), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // STRIPPING (omission of repeated material)
    // =====================================================
    
    // Subject + verb + noun + , + not + noun (e.g., "John likes coffee, not tea")
    lexicon.add_pattern_slots("stripping_subj_verb_noun_not_noun", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Adverb), r(WordType::NounSg)
    ]);
    
    // Subject + verb + noun + , + but + not + noun
    lexicon.add_pattern_slots("stripping_subj_verb_noun_but_not_noun", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // SLUICING (wh- ellipsis)
    // =====================================================
    
    // Subject + verb + something + but + I don't know + wh-
    lexicon.add_pattern_slots("sluicing_but_dont_know_wh", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb),
        r(WordType::Determiner)
    ]);
    
    // Subject + verb + something + , + but + I'm not sure + wh-
    lexicon.add_pattern_slots("sluicing_but_not_sure_wh", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Determiner)
    ]);
    
    // =====================================================
    // GAPPING (omission of verb)
    // =====================================================
    
    // Subject + verb + object + and + subject + object (e.g., "John eats apples and Mary oranges")
    lexicon.add_pattern_slots("gapping_subj_verb_obj_and_subj_obj", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::NounPl),
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::NounPl)
    ]);
    
    // =====================================================
    // ANSWER ELLIPSIS
    // =====================================================
    
    // Q: Who called? A: John (ellipsis)
    // Already handled by fragments
    
    // Q: What happened? A: An accident
    // Already handled by fragments
}
// patterns/fragments.rs - Noun phrase and fragment patterns
// (Bare nouns, noun phrases, pronouns - for chatbot input where full sentences aren't required)

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // Bare pronouns
    lexicon.add_pattern_slots("frag_pronoun_subj", vec![r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("frag_pronoun_sg3", vec![r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("frag_pronoun_obj", vec![r(WordType::PronounObj)]);
    
    // Standalone question words
    lexicon.add_pattern_slots("frag_qword_who", vec![r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("frag_qword_what", vec![r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("frag_qword_where", vec![r(WordType::Adverb)]);
    lexicon.add_pattern_slots("frag_qword_when", vec![r(WordType::Adverb)]);
    lexicon.add_pattern_slots("frag_qword_why", vec![r(WordType::Adverb)]);
    lexicon.add_pattern_slots("frag_qword_how", vec![r(WordType::Adverb)]);
    lexicon.add_pattern_slots("frag_question_word", vec![r(WordType::QuestionWord)]);
    
    // Bare nouns
    lexicon.add_pattern_slots("frag_noun_sg", vec![r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_noun_pl", vec![r(WordType::NounPl)]);
    
    // Determiner + Noun
    lexicon.add_pattern_slots("frag_det_noun_sg", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_det_noun_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    
    // Determiner + Adjective + Noun
    lexicon.add_pattern_slots("frag_det_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("frag_det_adj_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)
    ]);
    
    // Adjective + Noun (no determiner)
    lexicon.add_pattern_slots("frag_adj_noun_sg", vec![r(WordType::Adjective), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_adj_noun_pl", vec![r(WordType::Adjective), r(WordType::NounPl)]);
    
    // Multiple adjectives
    lexicon.add_pattern_slots("frag_det_adj_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("frag_adj_adj_noun_sg", vec![
        r(WordType::Adjective), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Possessive determiner + Noun
    lexicon.add_pattern_slots("frag_poss_noun_sg", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_poss_noun_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    
    // Possessive determiner + Adjective + Noun
    lexicon.add_pattern_slots("frag_poss_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // Number + Noun
    lexicon.add_pattern_slots("frag_num_noun_pl", vec![r(WordType::Number), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("frag_num_noun_sg", vec![r(WordType::Number), r(WordType::NounSg)]);
    
    // Demonstrative + Noun (this/that/these/those)
    lexicon.add_pattern_slots("frag_demo_noun_sg", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_demo_noun_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    
    // What about / How about fragments
    lexicon.add_pattern_slots("frag_what_about", vec![r(WordType::Determiner), r(WordType::Preposition)]);
    lexicon.add_pattern_slots("frag_how_about", vec![r(WordType::Determiner), r(WordType::Preposition)]);
    
    // Could it be that fragment
    lexicon.add_pattern_slots("frag_could_it_be_that", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Determiner)
    ]);
    
    // Could it be fragment (without "that")
    lexicon.add_pattern_slots("frag_could_it_be", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ]);

    // How long? / How far? / How often? (question word + adverb)
    lexicon.add_pattern_slots("frag_how_adv", vec![
        r(WordType::Determiner), r(WordType::Adverb)
    ]);

    // How long? with "long" as VerbBase (fallback)
    lexicon.add_pattern_slots("frag_how_verb", vec![
        r(WordType::Determiner), r(WordType::VerbBase)
    ]);

    // How + adjective fragments (How nice? How strange?)
    lexicon.add_pattern_slots("frag_how_adj", vec![
        r(WordType::Determiner), r(WordType::Adjective)
    ]);
    
    // Single character/symbol fragments
    lexicon.add_pattern_slots("frag_qmark", vec![r(WordType::Unknown)]);
}
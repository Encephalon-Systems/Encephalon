// patterns/fragments.rs - Noun phrase and fragment patterns
// (Bare nouns, noun phrases, pronouns - for chatbot input where full sentences aren't required)

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // STANDALONE QUESTION WORDS - HIGH PRIORITY (200)
    // Must match BEFORE error patterns (priority 90-100)
    // =====================================================
    
    lexicon.add_pattern_with_priority("frag_qword_what", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_where", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_when", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_why", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_who", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_whom", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_whose", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_which", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    lexicon.add_pattern_with_priority("frag_qword_how", vec![
        r(WordType::QuestionWord)
    ], 200);
    
    // =====================================================
    // BARE PRONOUNS
    // =====================================================
    lexicon.add_pattern_slots("frag_pronoun_subj", vec![r(WordType::PronounSubj)]);
    lexicon.add_pattern_slots("frag_pronoun_sg3", vec![r(WordType::PronounSg3)]);
    lexicon.add_pattern_slots("frag_pronoun_obj", vec![r(WordType::PronounObj)]);
    
    // =====================================================
    // STANDALONE QUESTION WORDS (fallback - lower priority)
    // Kept for backwards compatibility
    // =====================================================
    lexicon.add_pattern_slots("frag_question_word", vec![r(WordType::QuestionWord)]);
    
    // =====================================================
    // BARE NOUNS
    // =====================================================
    lexicon.add_pattern_slots("frag_noun_sg", vec![r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_noun_pl", vec![r(WordType::NounPl)]);
    
    // =====================================================
    // DETERMINER + NOUN
    // =====================================================
    lexicon.add_pattern_slots("frag_det_noun_sg", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_det_noun_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    
    // =====================================================
    // DETERMINER + ADJECTIVE + NOUN
    // =====================================================
    lexicon.add_pattern_slots("frag_det_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("frag_det_adj_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)
    ]);
    
    // =====================================================
    // ADJECTIVE + NOUN (no determiner)
    // =====================================================
    lexicon.add_pattern_slots("frag_adj_noun_sg", vec![r(WordType::Adjective), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_adj_noun_pl", vec![r(WordType::Adjective), r(WordType::NounPl)]);
    
    // =====================================================
    // MULTIPLE ADJECTIVES
    // =====================================================
    lexicon.add_pattern_slots("frag_det_adj_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    lexicon.add_pattern_slots("frag_adj_adj_noun_sg", vec![
        r(WordType::Adjective), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // POSSESSIVE DETERMINER + NOUN
    // =====================================================
    lexicon.add_pattern_slots("frag_poss_noun_sg", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_poss_noun_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    
    // =====================================================
    // POSSESSIVE DETERMINER + ADJECTIVE + NOUN
    // =====================================================
    lexicon.add_pattern_slots("frag_poss_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ]);
    
    // =====================================================
    // NUMBER + NOUN
    // =====================================================
    lexicon.add_pattern_slots("frag_num_noun_pl", vec![r(WordType::Number), r(WordType::NounPl)]);
    lexicon.add_pattern_slots("frag_num_noun_sg", vec![r(WordType::Number), r(WordType::NounSg)]);
    
    // =====================================================
    // DEMONSTRATIVE + NOUN (this/that/these/those)
    // =====================================================
    lexicon.add_pattern_slots("frag_demo_noun_sg", vec![r(WordType::Determiner), r(WordType::NounSg)]);
    lexicon.add_pattern_slots("frag_demo_noun_pl", vec![r(WordType::Determiner), r(WordType::NounPl)]);
    
    // =====================================================
    // WHAT ABOUT / HOW ABOUT fragments
    // =====================================================
    lexicon.add_pattern_slots("frag_what_about", vec![r(WordType::Determiner), r(WordType::Preposition)]);
    lexicon.add_pattern_slots("frag_how_about", vec![r(WordType::Determiner), r(WordType::Preposition)]);
    
    // =====================================================
    // COULD IT BE THAT fragment
    // =====================================================
    lexicon.add_pattern_slots("frag_could_it_be_that", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Determiner)
    ]);
    
    // =====================================================
    // COULD IT BE fragment (without "that")
    // =====================================================
    lexicon.add_pattern_slots("frag_could_it_be", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ]);

    // =====================================================
    // HOW LONG? / HOW FAR? / HOW OFTEN? (question word + adverb)
    // =====================================================
    lexicon.add_pattern_slots("frag_how_adv", vec![
        r(WordType::Determiner), r(WordType::Adverb)
    ]);

    // =====================================================
    // HOW LONG? with "long" as VerbBase (fallback)
    // =====================================================
    lexicon.add_pattern_slots("frag_how_verb", vec![
        r(WordType::Determiner), r(WordType::VerbBase)
    ]);

    // =====================================================
    // HOW + ADJECTIVE fragments (How nice? How strange?)
    // =====================================================
    lexicon.add_pattern_slots("frag_how_adj", vec![
        r(WordType::Determiner), r(WordType::Adjective)
    ]);
    
    // =====================================================
    // REDUCED WH- QUESTIONS (Where to? When to? Why not? What for?)
    // =====================================================
    lexicon.add_pattern_slots("reduced_q_where_to", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ]);
    lexicon.add_pattern_slots("reduced_q_when_to", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ]);
    lexicon.add_pattern_slots("reduced_q_why_not", vec![
        r(WordType::QuestionWord), r(WordType::Adverb)
    ]);
    lexicon.add_pattern_slots("reduced_q_what_for", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ]);
    lexicon.add_pattern_slots("reduced_q_how_so", vec![
        r(WordType::QuestionWord), r(WordType::Adverb)
    ]);
    
    // =====================================================
    // SINGLE CHARACTER/SYMBOL fragments
    // =====================================================
    lexicon.add_pattern_slots("frag_qmark", vec![r(WordType::Unknown)]);
}
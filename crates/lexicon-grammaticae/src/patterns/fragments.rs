// patterns/fragments.rs - Noun phrase and fragment patterns
// ALL patterns here are FRAGMENTS - not complete sentences

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let purpose = PatternPurpose::Fragment;
    let valid_fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // STANDALONE QUESTION WORDS (valid on their own or with "?")
    // =====================================================

    lexicon.add_pattern_with_purpose("frag_qword_what", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_where", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_when", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_why", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_who", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_whom", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_whose", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_which", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());

    lexicon.add_pattern_with_purpose("frag_qword_how", vec![
        r(WordType::QuestionWord)
    ], valid_fragment.clone());
    
    // =====================================================
    // SINGLE-WORD INTERJECTIONS AND GREETINGS
    // =====================================================
    
    // Greetings
    lexicon.add_pattern_with_purpose("frag_hello", vec![
        r(WordType::Interjection)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_hi", vec![
        r(WordType::Interjection)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_hey", vec![
        r(WordType::Interjection)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_greetings", vec![
        r(WordType::NounPl)
    ], valid_fragment.clone());
    
    // Affirmations/Negations
    lexicon.add_pattern_with_purpose("frag_yes", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_no", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_okay", vec![
        r(WordType::Adjective)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_sure", vec![
        r(WordType::Adjective)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_nope", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_yep", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Common responses
    lexicon.add_pattern_with_purpose("frag_help", vec![
        r(WordType::NounSg)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_thanks", vec![
        r(WordType::NounPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_thank_you", vec![
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_please", vec![
        r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Farewells
    lexicon.add_pattern_with_purpose("frag_goodbye", vec![
        r(WordType::Interjection)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_bye", vec![
        r(WordType::Interjection)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_see_ya", vec![
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], valid_fragment.clone());
    
    // =====================================================
    // BARE PRONOUNS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_pronoun_subj", vec![
        r(WordType::PronounSubj)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_pronoun_sg3", vec![
        r(WordType::PronounSg3)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_pronoun_obj", vec![
        r(WordType::PronounObj)
    ], purpose.clone());
    
    // =====================================================
    // BARE NOUNS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_noun_sg", vec![
        r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_noun_pl", vec![
        r(WordType::NounPl)
    ], purpose.clone());
    
    // =====================================================
    // DETERMINER + NOUN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_det_noun_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_det_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl)
    ], purpose.clone());
    
    // =====================================================
    // DETERMINER + ADJECTIVE + NOUN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_det_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_det_adj_noun_pl", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)
    ], purpose.clone());
    
    // =====================================================
    // ADJECTIVE + NOUN (no determiner)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_adj_noun_sg", vec![
        r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_adj_noun_pl", vec![
        r(WordType::Adjective), r(WordType::NounPl)
    ], purpose.clone());
    
    // =====================================================
    // MULTIPLE ADJECTIVES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_det_adj_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_adj_adj_noun_sg", vec![
        r(WordType::Adjective), r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // POSSESSIVE DETERMINER + NOUN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_poss_noun_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_poss_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl)
    ], purpose.clone());
    
    // =====================================================
    // POSSESSIVE DETERMINER + ADJECTIVE + NOUN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_poss_adj_noun_sg", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // NUMBER + NOUN
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_num_noun_pl", vec![
        r(WordType::Number), r(WordType::NounPl)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_num_noun_sg", vec![
        r(WordType::Number), r(WordType::NounSg)
    ], purpose.clone());
    
    // =====================================================
    // DEMONSTRATIVE + NOUN (this/that/these/those)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_demo_noun_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_demo_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl)
    ], purpose.clone());
    
    // =====================================================
    // WHAT ABOUT / HOW ABOUT fragments
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_what_about", vec![
        r(WordType::Determiner), r(WordType::Preposition)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("frag_how_about", vec![
        r(WordType::Determiner), r(WordType::Preposition)
    ], purpose.clone());
    
    // =====================================================
    // COULD IT BE THAT fragment
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_could_it_be_that", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl), r(WordType::Determiner)
    ], purpose.clone());
    
    // =====================================================
    // COULD IT BE fragment (without "that")
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_could_it_be", vec![
        r(WordType::Auxiliary), r(WordType::PronounSg3), r(WordType::VerbPl)
    ], purpose.clone());
    
    // =====================================================
    // HOW LONG? / HOW FAR? / HOW OFTEN? (question word + adverb)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_how_adv", vec![
        r(WordType::Determiner), r(WordType::Adverb)
    ], purpose.clone());
    
    // =====================================================
    // HOW + ADJECTIVE fragments (How nice? How strange?)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_how_adj", vec![
        r(WordType::Determiner), r(WordType::Adjective)
    ], purpose.clone());
    
    // =====================================================
    // REDUCED WH- QUESTIONS (Where to? When to? Why not? What for?)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("reduced_q_where_to", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("reduced_q_when_to", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("reduced_q_why_not", vec![
        r(WordType::QuestionWord), r(WordType::Adverb)
    ], purpose.clone());
    
    lexicon.add_pattern_with_purpose("reduced_q_what_for", vec![
        r(WordType::QuestionWord), r(WordType::Preposition)
    ], purpose.clone());
    
    // =====================================================
    // NOMINAL WH- CLAUSES (what you are, where you live)
    // These are NOUN PHRASES, not questions
    // Used as subjects or objects in sentences
    // =====================================================
    
    // General patterns
    lexicon.add_pattern_with_purpose("nom_what_subj_be", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_what_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_where_subj_be", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_where_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_when_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_why_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_how_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("nom_who_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // Specific patterns for common phrases
    lexicon.add_pattern_with_purpose("frag_what_you_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_what_you_were", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_what_i_am", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_what_he_is", vec![
        r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_what_she_is", vec![
        r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_what_it_is", vec![
        r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_what_they_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_where_you_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_who_you_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_how_you_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_why_you_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    lexicon.add_pattern_with_purpose("frag_when_you_are", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // =====================================================
    // SINGLE CHARACTER/SYMBOL fragments
    // =====================================================
    
    lexicon.add_pattern_with_purpose("frag_qmark", vec![
        r(WordType::Unknown)
    ], purpose);
}
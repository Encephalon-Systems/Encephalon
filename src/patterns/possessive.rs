// patterns/possessive.rs - Possessive apostrophe patterns (complete)

use crate::lexicon::{Lexicon, WordType};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // BASIC POSSESSIVES - SINGULAR NOUNS
    // =====================================================
    
    // Proper noun + apostrophe + s + noun
    // "John's car", "Mary's house"
    lexicon.add_pattern_slots("poss_name_apos_s_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
    ]);
    
    // Proper noun + apostrophe + s + adjective + noun
    lexicon.add_pattern_slots("poss_name_apos_s_adj_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::Adjective),            // "red"
        r(WordType::NounSg),               // "car"
    ]);
    
    // Determiner + noun + apostrophe + s + noun
    // "the cat's toy", "a dog's bone"
    lexicon.add_pattern_slots("poss_det_noun_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "cat"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "toy"
    ]);
    
    // Determiner + adjective + noun + apostrophe + s + noun
    // "the big cat's toy"
    lexicon.add_pattern_slots("poss_det_adj_noun_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::Adjective),            // "big"
        r(WordType::NounSg),               // "cat"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "toy"
    ]);
    
    // =====================================================
    // PLURAL POSSESSIVES
    // =====================================================
    
    // Plural noun + apostrophe (no s) + noun
    // "dogs' toys", "teachers' lounge"
    lexicon.add_pattern_slots("poss_pl_noun_apos_noun", vec![
        r(WordType::NounPl),               // "dogs"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounPl),               // "toys"
    ]);
    
    // Determiner + plural noun + apostrophe + noun
    // "the dogs' toys"
    lexicon.add_pattern_slots("poss_det_pl_noun_apos_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounPl),               // "dogs"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounPl),               // "toys"
    ]);
    
    // Irregular plural possessives (children's, men's, women's, people's)
    lexicon.add_pattern_slots("poss_irregular_pl_apos_s_noun", vec![
        r(WordType::NounPl),               // "children"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "books"
    ]);
    
    // Determiner + irregular plural + apostrophe + s + noun
    lexicon.add_pattern_slots("poss_det_irregular_pl_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounPl),               // "children"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "books"
    ]);
    
    // =====================================================
    // NAMES ENDING WITH S
    // =====================================================
    
    // Name ending with s + apostrophe only (no additional s)
    // "James' car", "Jesus' teachings"
    lexicon.add_pattern_slots("poss_name_s_apos_noun", vec![
        r(WordType::NounSg),               // "James"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "car"
    ]);
    
    // Name ending with s + apostrophe + s (alternative style)
    // "James's car" (some style guides prefer this)
    lexicon.add_pattern_slots("poss_name_s_apos_s_noun", vec![
        r(WordType::NounSg),               // "James"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
    ]);
    
    // =====================================================
    // COMPOUND POSSESSIVES
    // =====================================================
    
    // Compound possessives (joint ownership: John and Mary's house)
    lexicon.add_pattern_slots("poss_compound_and_apos_s_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Conjunction),          // "and"
        r(WordType::NounSg),               // "Mary"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "house"
    ]);
    
    // Compound possessives with determiner (the king and queen's palace)
    lexicon.add_pattern_slots("poss_compound_det_and_noun_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "king"
        r(WordType::Conjunction),          // "and"
        r(WordType::NounSg),               // "queen"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "palace"
    ]);
    
    // Compound possessives (individual ownership: John's and Mary's cars)
    lexicon.add_pattern_slots("poss_individual_apos_s_and_apos_s_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::Conjunction),          // "and"
        r(WordType::NounSg),               // "Mary"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounPl),               // "cars"
    ]);
    
    // =====================================================
    // POSSESSIVE WITH GERUNDS
    // =====================================================
    
    // Possessive with gerund (John's singing, the dog's barking)
    lexicon.add_pattern_slots("poss_noun_apos_s_gerund", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::VerbIng),              // "singing"
    ]);
    
    lexicon.add_pattern_slots("poss_det_noun_apos_s_gerund", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "dog"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::VerbIng),              // "barking"
    ]);
    
    // Possessive with gerund and object (John's singing the song)
    lexicon.add_pattern_slots("poss_noun_apos_s_gerund_noun", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::VerbIng),              // "singing"
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "song"
    ]);
    
    // =====================================================
    // POSSESSIVE PRONOUNS AS DETERMINERS
    // =====================================================
    
    // Possessive pronoun as determiner + noun (my book, your car)
    lexicon.add_pattern_slots("poss_det_pronoun_noun_sg", vec![
        r(WordType::Determiner),           // "my", "your", "his", "her", "its", "our", "their"
        r(WordType::NounSg),               // "book"
    ]);
    
    lexicon.add_pattern_slots("poss_det_pronoun_noun_pl", vec![
        r(WordType::Determiner),           // "my"
        r(WordType::NounPl),               // "books"
    ]);
    
    lexicon.add_pattern_slots("poss_det_pronoun_adj_noun", vec![
        r(WordType::Determiner),           // "my"
        r(WordType::Adjective),            // "red"
        r(WordType::NounSg),               // "book"
    ]);
    
    lexicon.add_pattern_slots("poss_det_pronoun_adj_adj_noun", vec![
        r(WordType::Determiner),           // "my"
        r(WordType::Adjective),            // "big"
        r(WordType::Adjective),            // "red"
        r(WordType::NounSg),               // "book"
    ]);
    
    // =====================================================
    // INDEPENDENT POSSESSIVES
    // =====================================================
    
    // Independent possessives (mine, yours, hers, ours, theirs)
    lexicon.add_pattern_slots("poss_independent_mine", vec![
        r(WordType::PronounSubj)            // "mine"
    ]);
    
    lexicon.add_pattern_slots("poss_independent_yours", vec![
        r(WordType::PronounSubj)            // "yours"
    ]);
    
    lexicon.add_pattern_slots("poss_independent_hers", vec![
        r(WordType::PronounSubj)            // "hers"
    ]);
    
    lexicon.add_pattern_slots("poss_independent_ours", vec![
        r(WordType::PronounSubj)            // "ours"
    ]);
    
    lexicon.add_pattern_slots("poss_independent_theirs", vec![
        r(WordType::PronounSubj)            // "theirs"
    ]);
    
    // Independent possessive as subject complement (It is mine)
    lexicon.add_pattern_slots("poss_independent_copula", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::PronounSubj)
    ]);
    
    // =====================================================
    // "OF" POSSESSIVES (alternative to 's)
    // =====================================================
    
    // Possessive with "of" (the car of my friend)
    lexicon.add_pattern_slots("poss_of_det_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "car"
        r(WordType::Preposition),          // "of"
        r(WordType::Determiner),           // "my"
        r(WordType::NounSg),               // "friend"
    ]);
    
    lexicon.add_pattern_slots("poss_of_noun", vec![
        r(WordType::NounSg),               // "color"
        r(WordType::Preposition),          // "of"
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "sky"
    ]);
    
    lexicon.add_pattern_slots("poss_of_det_adj_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "house"
        r(WordType::Preposition),          // "of"
        r(WordType::Determiner),           // "the"
        r(WordType::Adjective),            // "old"
        r(WordType::NounSg),               // "man"
    ]);
    
    // =====================================================
    // DOUBLE POSSESSIVE (of + possessive)
    // =====================================================
    
    // Double possessive (of + possessive)
    // "a friend of John's", "a car of my mother's"
    lexicon.add_pattern_slots("double_poss_of_name_apos_s", vec![
        r(WordType::Determiner),           // "a"
        r(WordType::NounSg),               // "friend"
        r(WordType::Preposition),          // "of"
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
    ]);
    
    lexicon.add_pattern_slots("double_poss_of_det_noun_apos_s", vec![
        r(WordType::Determiner),           // "a"
        r(WordType::NounSg),               // "car"
        r(WordType::Preposition),          // "of"
        r(WordType::Determiner),           // "my"
        r(WordType::NounSg),               // "mother"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
    ]);
    
    lexicon.add_pattern_slots("double_poss_of_pronoun", vec![
        r(WordType::Determiner),           // "a"
        r(WordType::NounSg),               // "friend"
        r(WordType::Preposition),          // "of"
        r(WordType::PronounSubj),          // "mine"
    ]);
    
    // =====================================================
    // POSSESSIVE WITH NOUN PHRASE AS POSSESSOR
    // =====================================================
    
    // Possessive with noun phrase as possessor (the man next door's car)
    lexicon.add_pattern_slots("poss_np_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "man"
        r(WordType::Adverb),               // "next"
        r(WordType::NounSg),               // "door"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
    ]);
    
    // Possessive with adjective + noun phrase
    lexicon.add_pattern_slots("poss_adj_np_apos_s_noun", vec![
        r(WordType::Determiner),           // "the"
        r(WordType::Adjective),            // "tall"
        r(WordType::NounSg),               // "man"
        r(WordType::Adverb),               // "next"
        r(WordType::NounSg),               // "door"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
    ]);
    
    // =====================================================
    // POSSESSIVE WITH "ELSE"
    // =====================================================
    
    // Possessive with "else" (somebody else's car)
    lexicon.add_pattern_slots("poss_else_apos_s_noun", vec![
        r(WordType::NounSg),               // "somebody"
        r(WordType::Adverb),               // "else"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
    ]);
    
    lexicon.add_pattern_slots("poss_else_apos_s_noun_pl", vec![
        r(WordType::NounPl),               // "somebody"
        r(WordType::Adverb),               // "else"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounPl),               // "cars"
    ]);
    
    // =====================================================
    // POSSESSIVE AS SUBJECT IN SENTENCES
    // =====================================================
    
    // Possessive as subject in progressive sentence
    // "John's dog is chasing the cat"
    lexicon.add_pattern_slots("poss_subj_apos_s_noun_prog_obj", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "dog"
        r(WordType::VerbBe),               // "is"
        r(WordType::VerbIng),              // "chasing"
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "cat"
    ]);
    
    // Possessive as subject in simple sentence
    // "John's car is red"
    lexicon.add_pattern_slots("poss_subj_apos_s_noun_copula_adj", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "car"
        r(WordType::VerbBe),               // "is"
        r(WordType::Adjective),            // "red"
    ]);
    
    // Possessive as subject with transitive verb
    // "John's dog chased the cat"
    lexicon.add_pattern_slots("poss_subj_apos_s_noun_verb_obj", vec![
        r(WordType::NounSg),               // "John"
        r(WordType::Apostrophe),           // "'"
        r(WordType::NounSg),               // "s"
        r(WordType::NounSg),               // "dog"
        r(WordType::VerbPast),             // "chased"
        r(WordType::Determiner),           // "the"
        r(WordType::NounSg),               // "cat"
    ]);
}
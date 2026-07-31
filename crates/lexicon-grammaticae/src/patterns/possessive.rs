// patterns/possessive.rs - Possessive apostrophe patterns
// FIXED: Noun phrases marked as Fragment, complete sentences have verbs

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // NOUN PHRASE POSSESSIVES - FRAGMENTS (not complete sentences)
    // These are noun phrases like "John's car", NOT complete sentences
    // =====================================================
    
    // "John's car" - NOUN PHRASE
    lexicon.add_pattern_with_purpose("poss_name_apos_s_noun", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // "John's red car" - NOUN PHRASE with adjective
    lexicon.add_pattern_with_purpose("poss_name_apos_s_adj_noun", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), 
        r(WordType::Adjective), r(WordType::NounSg)
    ], fragment.clone());
    
    // "the cat's toy" - NOUN PHRASE with determiner
    lexicon.add_pattern_with_purpose("poss_det_noun_apos_s_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Apostrophe), 
        r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // "the big cat's toy" - NOUN PHRASE with determiner and adjective
    lexicon.add_pattern_with_purpose("poss_det_adj_noun_apos_s_noun", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), 
        r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // "dogs' toys" - PLURAL POSSESSIVE NOUN PHRASE
    lexicon.add_pattern_with_purpose("poss_pl_noun_apos_noun", vec![
        r(WordType::NounPl), r(WordType::Apostrophe), r(WordType::NounPl)
    ], fragment.clone());
    
    // "the dogs' toys" - PLURAL POSSESSIVE with determiner
    lexicon.add_pattern_with_purpose("poss_det_pl_noun_apos_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Apostrophe), r(WordType::NounPl)
    ], fragment.clone());
    
    // "children's books" - IRREGULAR PLURAL POSSESSIVE
    lexicon.add_pattern_with_purpose("poss_irregular_pl_apos_s_noun", vec![
        r(WordType::NounPl), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounPl)
    ], fragment.clone());
    
    // "the children's books" - IRREGULAR PLURAL with determiner
    lexicon.add_pattern_with_purpose("poss_det_irregular_pl_apos_s_noun", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::Apostrophe), 
        r(WordType::NounSg), r(WordType::NounPl)
    ], fragment.clone());
    
    // "James' car" - NAME ENDING WITH S (apostrophe only)
    lexicon.add_pattern_with_purpose("poss_name_s_apos_noun", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg)
    ], fragment.clone());
    
    // "James's car" - NAME ENDING WITH S (apostrophe + s)
    lexicon.add_pattern_with_purpose("poss_name_s_apos_s_noun", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // "John and Mary's house" - COMPOUND POSSESSIVE (joint ownership)
    lexicon.add_pattern_with_purpose("poss_compound_and_apos_s_noun", vec![
        r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg), 
        r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // "the king and queen's palace" - COMPOUND with determiner
    lexicon.add_pattern_with_purpose("poss_compound_det_and_noun_apos_s_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), 
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // "John's and Mary's cars" - INDIVIDUAL OWNERSHIP (each has own)
    lexicon.add_pattern_with_purpose("poss_individual_apos_s_and_apos_s_noun", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), 
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Apostrophe), 
        r(WordType::NounSg), r(WordType::NounPl)
    ], fragment.clone());
    
    // "John's singing" - POSSESSIVE WITH GERUND (noun phrase)
    lexicon.add_pattern_with_purpose("poss_noun_apos_s_gerund", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::VerbIng)
    ], fragment.clone());
    
    // "the dog's barking" - POSSESSIVE WITH GERUND and determiner
    lexicon.add_pattern_with_purpose("poss_det_noun_apos_s_gerund", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Apostrophe), 
        r(WordType::NounSg), r(WordType::VerbIng)
    ], fragment.clone());
    
    // "of" possessives (alternative to 's) - NOUN PHRASES
    lexicon.add_pattern_with_purpose("poss_of_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_of_noun", vec![
        r(WordType::NounSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // Double possessive "a friend of John's" - NOUN PHRASE
    lexicon.add_pattern_with_purpose("double_poss_of_name_apos_s", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), 
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg)
    ], fragment.clone());
    
    // "somebody else's car" - POSSESSIVE WITH "ELSE"
    lexicon.add_pattern_with_purpose("poss_else_apos_s_noun", vec![
        r(WordType::NounSg), r(WordType::Adverb), r(WordType::Apostrophe), 
        r(WordType::NounSg), r(WordType::NounSg)
    ], fragment.clone());
    
    // =====================================================
    // COMPLETE SENTENCES WITH POSSESSIVES (require verbs)
    // These ARE complete sentences because they have a verb
    // =====================================================
    
    // "John's car is red" - COMPLETE SENTENCE
    lexicon.add_pattern_with_purpose("poss_sentence_noun_apos_s_noun_be_adj", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // "The cat's toy is broken" - COMPLETE SENTENCE
    lexicon.add_pattern_with_purpose("poss_sentence_det_noun_apos_s_noun_be_adj", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Apostrophe), 
        r(WordType::NounSg), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // "John's dog chased the cat" - COMPLETE SENTENCE with transitive verb
    lexicon.add_pattern_with_purpose("poss_sentence_noun_apos_s_noun_verb_det_noun", vec![
        r(WordType::NounSg), r(WordType::Apostrophe), r(WordType::NounSg), r(WordType::NounSg),
        r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // "The cat's toy belongs to the dog" - COMPLETE SENTENCE with preposition.
    // (Re-slotted to match its own gloss: the old sig had a doubled head noun
    // and a PLURAL verb after the singular head — unsatisfiable under the
    // agreement walk for any fill.)
    lexicon.add_pattern_with_purpose("poss_sentence_det_noun_apos_s_noun_verb_prep_det_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Apostrophe),
        r(WordType::NounSg), r(WordType::VerbSg),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // POSSESSIVE PRONOUNS as DETERMINERS - FRAGMENTS (noun phrases)
    // These are noun phrases like "my book", NOT complete sentences
    // =====================================================
    
    lexicon.add_pattern_with_purpose("poss_det_pronoun_noun_sg", vec![
        r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_det_pronoun_noun_pl", vec![
        r(WordType::Determiner), r(WordType::NounPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_det_pronoun_adj_noun", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], fragment.clone());
    
    // =====================================================
    // INDEPENDENT POSSESSIVES (mine, yours, hers, ours, theirs) - FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("poss_independent_mine", vec![
        r(WordType::PronounSubj)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_independent_yours", vec![
        r(WordType::PronounSubj)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_independent_hers", vec![
        r(WordType::PronounSubj)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_independent_ours", vec![
        r(WordType::PronounSubj)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("poss_independent_theirs", vec![
        r(WordType::PronounSubj)
    ], fragment.clone());
    
    // Independent possessive as subject complement (It is mine) - COMPLETE SENTENCE
    lexicon.add_pattern_with_purpose("poss_independent_copula", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::PronounSubj)
    ], sentence);
}
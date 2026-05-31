// patterns/parallelism.rs - Parallel structure patterns
// All parallelism patterns are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let fragment_purpose = PatternPurpose::Fragment;
    
    // =====================================================
    // CORRELATIVE CONJUNCTION PARALLELISM
    // =====================================================
    
    // Both...and (nouns)
    lexicon.add_pattern_with_purpose("parallel_both_and_nouns", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Both...and (adjectives)
    lexicon.add_pattern_with_purpose("parallel_both_and_adjs", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), 
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // Either...or (nouns)
    lexicon.add_pattern_with_purpose("parallel_either_or_nouns", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounSg),
        r(WordType::VerbSg)
    ], sentence_purpose.clone());
    
    // Neither...nor (verbs)
    lexicon.add_pattern_with_purpose("parallel_neither_nor_verbs", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Conjunction), r(WordType::VerbPl),
        r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // Not only...but also (adjectives)
    lexicon.add_pattern_with_purpose("parallel_not_only_but_also_adjs", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // Not only...but also (verbs)
    lexicon.add_pattern_with_purpose("parallel_not_only_but_also_verbs", vec![
        r(WordType::PronounSubj), r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // COMPARATIVE PARALLELISM
    // =====================================================
    
    // More...than (nouns)
    lexicon.add_pattern_with_purpose("parallel_more_than_nouns", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounPl),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Less...than (adjectives)
    lexicon.add_pattern_with_purpose("parallel_less_than_adjs", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // As...as (adjectives)
    lexicon.add_pattern_with_purpose("parallel_as_as_adjs", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj)
    ], sentence_purpose.clone());
    
    // The same...as (nouns)
    lexicon.add_pattern_with_purpose("parallel_same_as", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // =====================================================
    // VERB PHRASE PARALLELISM
    // =====================================================
    
    // She sings, dances, and acts
    lexicon.add_pattern_with_purpose("parallel_verb_series_three", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbSg),
        r(WordType::Conjunction), r(WordType::VerbSg)
    ], sentence_purpose.clone());
    
    // He can run, jump, and swim
    lexicon.add_pattern_with_purpose("parallel_modal_verb_series", vec![
        r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPl), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // They were laughing, talking, and eating
    lexicon.add_pattern_with_purpose("parallel_progressive_series", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbIng), r(WordType::VerbIng),
        r(WordType::Conjunction), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // =====================================================
    // NOUN PHRASE PARALLELISM
    // =====================================================
    
    // I like apples, oranges, and bananas
    lexicon.add_pattern_with_purpose("parallel_noun_series_three", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl), r(WordType::NounPl),
        r(WordType::Conjunction), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // She bought a dress, a hat, and shoes
    lexicon.add_pattern_with_purpose("parallel_det_noun_series", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // The red, white, and blue flag
    lexicon.add_pattern_with_purpose("parallel_adj_series_fragment", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // =====================================================
    // PREPOSITIONAL PHRASE PARALLELISM
    // =====================================================
    
    // She traveled by train, by bus, and by plane
    lexicon.add_pattern_with_purpose("parallel_prep_phrase_series", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He is in the kitchen, the bathroom, or the garage
    lexicon.add_pattern_with_purpose("parallel_prep_noun_series", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // CLAUSE PARALLELISM
    // =====================================================
    
    // I came, I saw, I conquered
    lexicon.add_pattern_with_purpose("parallel_clause_series", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // Whether you stay or you leave, I support you
    lexicon.add_pattern_with_purpose("parallel_whether_or", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INFINITIVE PARALLELISM
    // =====================================================
    
    // She wants to sing, to dance, and to act
    lexicon.add_pattern_with_purpose("parallel_infinitive_series", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // To err is human, to forgive divine
    lexicon.add_pattern_with_purpose("parallel_infinitive_subject", vec![
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // =====================================================
    // GERUND PARALLELISM
    // =====================================================
    
    // Running, jumping, and swimming are fun
    lexicon.add_pattern_with_purpose("parallel_gerund_series_subject", vec![
        r(WordType::VerbIng), r(WordType::VerbIng), r(WordType::Conjunction), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence_purpose.clone());
    
    // She enjoys reading, writing, and painting
    lexicon.add_pattern_with_purpose("parallel_gerund_series_object", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbIng), r(WordType::VerbIng),
        r(WordType::Conjunction), r(WordType::VerbIng)
    ], sentence_purpose);
}
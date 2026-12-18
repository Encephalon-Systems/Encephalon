// patterns/participle_phrases.rs - Participle phrase patterns

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // PRESENT PARTICIPLE PHRASES (-ing)
    // =====================================================
    
    // Running quickly, he caught the bus
    lexicon.add_pattern_with_purpose("part_ing_phrase_subject_verb", vec![
        r(WordType::VerbIng), r(WordType::Adverb),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Walking down the street, I saw a friend
    lexicon.add_pattern_with_purpose("part_ing_phrase_comma_subject_verb", vec![
        r(WordType::VerbIng), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Feeling tired, she went to bed
    lexicon.add_pattern_with_purpose("part_ing_phrase_with_object", vec![
        r(WordType::VerbIng), r(WordType::Adjective),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg)
    ], sentence.clone());
    
    // Not knowing the answer, I guessed
    lexicon.add_pattern_with_purpose("part_ing_phrase_negative", vec![
        r(WordType::Adverb), r(WordType::VerbIng), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Having finished my work, I left
    lexicon.add_pattern_with_purpose("part_perfect_ing_phrase", vec![
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Having been warned, he was careful
    lexicon.add_pattern_with_purpose("part_passive_perfect_ing", vec![
        r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbPast),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // PAST PARTICIPLE PHRASES (-ed/en)
    // =====================================================
    
    // Exhausted by the trip, he slept
    lexicon.add_pattern_with_purpose("part_past_phrase_subject_verb", vec![
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Written in haste, the essay had errors
    lexicon.add_pattern_with_purpose("part_past_phrase_comma_subject_verb", vec![
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::NounPl)
    ], sentence.clone());
    
    // Born in Paris, she speaks French
    lexicon.add_pattern_with_purpose("part_past_phrase_origin", vec![
        r(WordType::VerbPast), r(WordType::Preposition), r(WordType::NounSg),
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::NounSg)
    ], sentence.clone());
    
    // Broken and bruised, he continued
    lexicon.add_pattern_with_purpose("part_past_phrase_multiple", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::VerbPast),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Given more time, I would finish
    lexicon.add_pattern_with_purpose("part_past_phrase_conditional", vec![
        r(WordType::VerbPast), r(WordType::Adjective), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // ABSOLUTE PHRASES (nominative absolute)
    // =====================================================
    
    // The weather being nice, we went outside
    lexicon.add_pattern_with_purpose("abs_phrase_subject_verb", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence.clone());
    
    // His work finished, he went home
    lexicon.add_pattern_with_purpose("abs_phrase_past_participle", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb)
    ], sentence.clone());
    
    // The race having ended, the crowd left. ("having" is VerbIng; the slot
    // was VerbPl, so this only ever matched "the boy have made the boy
    // walked", an agreement error.)
    lexicon.add_pattern_with_purpose("abs_phrase_perfect", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng), r(WordType::VerbPast),
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Her heart pounding, she opened the door
    lexicon.add_pattern_with_purpose("abs_phrase_ing", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // REDUCED RELATIVE CLAUSES (participle phrases)
    // =====================================================
    
    // The man sitting there is my brother
    lexicon.add_pattern_with_purpose("reduced_rel_ing_phrase", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng), r(WordType::Adverb),
        r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // The car parked outside is mine
    lexicon.add_pattern_with_purpose("reduced_rel_past_phrase", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbBe), r(WordType::Determiner)
    ], sentence.clone());
    
    // The children playing in the yard are happy
    lexicon.add_pattern_with_purpose("reduced_rel_ing_with_prep", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // PARTICIPLE PHRASES AS OBJECT COMPLEMENTS
    // =====================================================
    
    // I saw him running away
    lexicon.add_pattern_with_purpose("part_obj_complement_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj),
        r(WordType::VerbIng), r(WordType::Adverb)
    ], sentence.clone());
    
    // She heard the door closing
    lexicon.add_pattern_with_purpose("part_obj_complement_ing_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbIng)
    ], sentence.clone());
    
    // They found the window broken
    lexicon.add_pattern_with_purpose("part_obj_complement_past", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::VerbPast)
    ], sentence);
}
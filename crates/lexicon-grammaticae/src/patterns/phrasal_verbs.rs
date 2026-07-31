// patterns/phrasal_verbs.rs - Phrasal verb patterns (verb + particle)
// All phrasal verb patterns are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    
    // =====================================================
    // INSEPARABLE PHRASAL VERBS (verb + particle + object)
    // =====================================================
    
    // I look after my sister
    lexicon.add_pattern_with_purpose("phrasal_look_after_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She ran into an old friend
    lexicon.add_pattern_with_purpose("phrasal_ran_into_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He gets over difficulties quickly
    lexicon.add_pattern_with_purpose("phrasal_gets_over_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::NounPl), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // They went through a difficult time
    lexicon.add_pattern_with_purpose("phrasal_went_through_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // We look forward to the meeting
    lexicon.add_pattern_with_purpose("phrasal_look_forward_to_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // SEPARABLE PHRASAL VERBS (verb + object + particle)
    // =====================================================
    
    // I turned off the light
    lexicon.add_pattern_with_purpose("phrasal_turned_off_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She picked up the book
    lexicon.add_pattern_with_purpose("phrasal_picked_up_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He put on his coat
    lexicon.add_pattern_with_purpose("phrasal_put_on_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // They called off the meeting
    lexicon.add_pattern_with_purpose("phrasal_called_off_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // I threw away the trash
    lexicon.add_pattern_with_purpose("phrasal_threw_away_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // SEPARABLE WITH PRONOUN OBJECT (verb + particle + pronoun)
    // =====================================================
    
    // I turned it off
    lexicon.add_pattern_with_purpose("phrasal_verb_pronoun_particle", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // She picked them up
    lexicon.add_pattern_with_purpose("phrasal_picked_pronoun_up", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // He put it on
    lexicon.add_pattern_with_purpose("phrasal_put_pronoun_on", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // They called it off
    lexicon.add_pattern_with_purpose("phrasal_called_pronoun_off", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // =====================================================
    // THREE-WORD PHRASAL VERBS
    // =====================================================
    
    // I put up with his behavior
    lexicon.add_pattern_with_purpose("phrasal_put_up_with_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She came up with a solution
    lexicon.add_pattern_with_purpose("phrasal_came_up_with_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // He looks down on his coworkers
    lexicon.add_pattern_with_purpose("phrasal_looks_down_on_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // They got away with the crime
    lexicon.add_pattern_with_purpose("phrasal_got_away_with_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // I will not put up with this
    lexicon.add_pattern_with_purpose("phrasal_wont_put_up_with_det", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Preposition), r(WordType::Determiner)
    ], sentence_purpose.clone());
    
    // =====================================================
    // INTRANSITIVE PHRASAL VERBS (no object)
    // =====================================================
    
    // The plane took off
    lexicon.add_pattern_with_purpose("phrasal_took_off_intrans", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // I woke up early
    lexicon.add_pattern_with_purpose("phrasal_woke_up_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::Adverb)
    ], sentence_purpose.clone());
    
    // The meeting broke up
    lexicon.add_pattern_with_purpose("phrasal_broke_up_noun", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // Prices went up
    lexicon.add_pattern_with_purpose("phrasal_went_up_noun", vec![
        r(WordType::NounPl), r(WordType::VerbPast), r(WordType::Preposition)
    ], sentence_purpose.clone());
    
    // =====================================================
    // PHRASAL VERBS WITH GERUND OBJECTS
    // =====================================================
    
    // I gave up smoking
    lexicon.add_pattern_with_purpose("phrasal_gave_up_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // She ended up leaving
    lexicon.add_pattern_with_purpose("phrasal_ended_up_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // He keeps on talking
    lexicon.add_pattern_with_purpose("phrasal_keeps_on_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::VerbIng)
    ], sentence_purpose.clone());
    
    // They went on working
    lexicon.add_pattern_with_purpose("phrasal_went_on_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Preposition), r(WordType::VerbIng)
    ], sentence_purpose);
}
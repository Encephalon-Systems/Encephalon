// patterns/idioms.rs - Fixed idiomatic expressions
// Many idioms are FRAGMENTS, some are COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence_purpose = PatternPurpose::Sentence;
    let fragment_purpose = PatternPurpose::Fragment;
    let valid_fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // IDIOMS AS COMPLETE SENTENCES
    // =====================================================
    
    // It's raining cats and dogs
    lexicon.add_pattern_with_purpose("idiom_raining_cats_dogs", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::NounPl), r(WordType::Conjunction), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // The ball is in your court
    lexicon.add_pattern_with_purpose("idiom_ball_in_your_court", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // Actions speak louder than words
    lexicon.add_pattern_with_purpose("idiom_actions_speak_louder", vec![
        r(WordType::NounPl), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Conjunction), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // Time flies when you're having fun
    lexicon.add_pattern_with_purpose("idiom_time_flies_when", vec![
        r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // The early bird catches the worm
    lexicon.add_pattern_with_purpose("idiom_early_bird_catches", vec![
        r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // IDIOMS AS FRAGMENTS (proverbs, sayings)
    // =====================================================
    
    // Better late than never
    lexicon.add_pattern_with_purpose("idiom_better_late_than_never", vec![
        r(WordType::Adjective), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // Easier said than done
    lexicon.add_pattern_with_purpose("idiom_easier_said_than_done", vec![
        r(WordType::Adjective), r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::VerbPast)
    ], valid_fragment.clone());
    
    // No pain, no gain
    lexicon.add_pattern_with_purpose("idiom_no_pain_no_gain", vec![
        r(WordType::Adverb), r(WordType::NounSg), r(WordType::Adverb), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // Once in a blue moon
    lexicon.add_pattern_with_purpose("idiom_once_in_blue_moon", vec![
        r(WordType::Adverb), r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // When in Rome, do as the Romans do
    lexicon.add_pattern_with_purpose("idiom_when_in_rome", vec![
        r(WordType::Conjunction), r(WordType::Preposition), r(WordType::NounSg), r(WordType::VerbPl), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // =====================================================
    // IDIOMS WITH "HAVE"
    // =====================================================
    
    // I have a headache
    lexicon.add_pattern_with_purpose("idiom_have_headache", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She has a cold
    lexicon.add_pattern_with_purpose("idiom_has_cold", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // They have a good time
    lexicon.add_pattern_with_purpose("idiom_have_good_time", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // I have no idea
    lexicon.add_pattern_with_purpose("idiom_have_no_idea", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // =====================================================
    // IDIOMS WITH "TAKE"
    // =====================================================
    
    // Take it easy
    lexicon.add_pattern_with_purpose("idiom_take_it_easy", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Adjective)
    ], fragment_purpose.clone());
    
    // Take your time
    lexicon.add_pattern_with_purpose("idiom_take_your_time", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // I take it for granted
    lexicon.add_pattern_with_purpose("idiom_take_for_granted", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Preposition), r(WordType::VerbPast)
    ], sentence_purpose.clone());
    
    // =====================================================
    // IDIOMS WITH "GET"
    // =====================================================
    
    // Get over it
    lexicon.add_pattern_with_purpose("idiom_get_over_it", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::PronounObj)
    ], fragment_purpose.clone());
    
    // I get the picture
    lexicon.add_pattern_with_purpose("idiom_get_picture", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She gets on my nerves
    lexicon.add_pattern_with_purpose("idiom_gets_on_nerves", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // IDIOMS WITH "KEEP"
    // =====================================================
    
    // Keep in touch
    lexicon.add_pattern_with_purpose("idiom_keep_in_touch", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // Keep up the good work
    lexicon.add_pattern_with_purpose("idiom_keep_up_good_work", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // I keep an eye on it
    lexicon.add_pattern_with_purpose("idiom_keep_eye_on", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj)
    ], sentence_purpose.clone());
    
    // =====================================================
    // IDIOMS WITH "MAKE"
    // =====================================================
    
    // Make up your mind
    lexicon.add_pattern_with_purpose("idiom_make_up_mind", vec![
        r(WordType::VerbPl), r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // I made a mistake
    lexicon.add_pattern_with_purpose("idiom_made_mistake", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // She makes a difference
    lexicon.add_pattern_with_purpose("idiom_makes_difference", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence_purpose.clone());
    
    // They make ends meet
    lexicon.add_pattern_with_purpose("idiom_make_ends_meet", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounPl), r(WordType::VerbPl)
    ], sentence_purpose.clone());
    
    // =====================================================
    // IDIOMS WITH "PLAY" AND "HIT"
    // =====================================================
    
    // Play it by ear
    lexicon.add_pattern_with_purpose("idiom_play_by_ear", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::Preposition), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // Hit the sack
    lexicon.add_pattern_with_purpose("idiom_hit_sack", vec![
        r(WordType::VerbPl), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment_purpose.clone());
    
    // =====================================================
    // COMPARATIVE IDIOMS
    // =====================================================
    
    // As good as gold
    lexicon.add_pattern_with_purpose("idiom_as_good_as_gold", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // As busy as a bee
    lexicon.add_pattern_with_purpose("idiom_as_busy_as_bee", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // As light as a feather
    lexicon.add_pattern_with_purpose("idiom_as_light_as_feather", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], valid_fragment.clone());
    
    // As clear as crystal
    lexicon.add_pattern_with_purpose("idiom_as_clear_as_crystal", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Conjunction), r(WordType::NounSg)
    ], valid_fragment);
}
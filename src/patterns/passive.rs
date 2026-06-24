// patterns/passive.rs - Passive voice patterns (be + past participle)
// FIXED: Only complete passive sentences

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPLETE PASSIVE SENTENCES
    // =====================================================
    
    // Basic passive
    lexicon.add_pattern_with_purpose("passive_sg3_is_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast), o(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("passive_noun_sg_is_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), o(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("passive_noun_pl_are_pastpart", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbBe), r(WordType::VerbPast), o(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    // Passive with "by" phrase
    lexicon.add_pattern_with_purpose("passive_noun_sg_is_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("passive_noun_pl_are_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounPl),
        r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Past passive
    lexicon.add_pattern_with_purpose("passive_past_sg3_was_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("passive_past_noun_sg_was_pastpart_by_noun", vec![
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbBe), r(WordType::VerbPast), r(WordType::Preposition),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Modal passive
    lexicon.add_pattern_with_purpose("passive_modal_pronoun_aux_be_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbBe), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // REMOVED: Passive questions (handled in questions module)
    // REMOVED: Incomplete passive patterns (fragments)
    // =====================================================
}
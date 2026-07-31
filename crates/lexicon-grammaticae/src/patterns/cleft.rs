// patterns/cleft.rs - Cleft sentence patterns
// FIXED: Some patterns as FRAGMENTS, complete ones as SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // THERE-CLEFTS - FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("cleft_there_is_noun_that_clause", vec![
        r(WordType::Adverb), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // IT-CLEFTS - COMPLETE SENTENCES
    // =====================================================
    
    // It is/was + noun + that + clause
    lexicon.add_pattern_with_purpose("cleft_it_is_noun_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // It is/was + pronoun + that + clause
    lexicon.add_pattern_with_purpose("cleft_it_is_pronoun_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::PronounSubj),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // It is/was + noun + who + clause (for people)
    lexicon.add_pattern_with_purpose("cleft_it_is_noun_who_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // It is/was + noun + where + clause (for places)
    lexicon.add_pattern_with_purpose("cleft_it_is_noun_where_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // It is/was + adjective + that + clause
    lexicon.add_pattern_with_purpose("cleft_it_is_adj_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // WH-CLEFTS (What X is Y) - COMPLETE SENTENCES
    // =====================================================
    
    // What + subject + verb + is + noun phrase
    lexicon.add_pattern_with_purpose("cleft_what_subj_verb_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // What + subject + need/want + is + noun phrase
    lexicon.add_pattern_with_purpose("cleft_what_subj_need_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // What + subject + verb + is + to + verb (infinitive)
    lexicon.add_pattern_with_purpose("cleft_what_subj_verb_is_to_verb", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::Preposition), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // ALL-CLEFTS (All X need is Y) - COMPLETE SENTENCES
    // =====================================================
    
    // All + subject + need + is + noun phrase
    lexicon.add_pattern_with_purpose("cleft_all_subj_need_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // All + subject + want + is + noun phrase
    lexicon.add_pattern_with_purpose("cleft_all_subj_want_is_np", vec![
        r(WordType::Determiner), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // PSEUDO-CLEFTS - COMPLETE SENTENCES
    // =====================================================
    
    // The reason + is + that + clause
    lexicon.add_pattern_with_purpose("cleft_reason_is_that_clause", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // The thing + is + that + clause
    lexicon.add_pattern_with_purpose("cleft_thing_is_that_clause", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
    
    // The problem + is + that + clause
    lexicon.add_pattern_with_purpose("cleft_problem_is_that_clause", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], PatternPurpose::Sentence);
}
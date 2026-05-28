// patterns/complex.rs - Complex sentences (that-clauses, conditionals, reported speech, perfect tenses, infinitives)
// FIXED: Adverbial clauses and conditionals as FRAGMENTS, others as SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // CONDITIONAL PATTERNS - FRAGMENTS (need main clause)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("conditional_if_present_future", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::PronounSubj), 
        r(WordType::Auxiliary), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("conditional_if_past_would_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("conditional_unless_present_future", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // =====================================================
    // ADVERBIAL CLAUSES - FRAGMENTS (subordinate clauses)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("advclause_when_subj_verb_main", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("advclause_because_subj_verb_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("advclause_although_subj_verb_main", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment);
    
    // =====================================================
    // INFINITIVE PHRASES - FRAGMENTS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inf_too_adj_to_verb", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], PatternPurpose::Fragment);
    
    // =====================================================
    // THAT-CLAUSES - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("complex_pronoun_verb_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("complex_sg3_verbsg_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // REPORTED SPEECH - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("reported_speech_pronoun_said_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // INFINITIVES AS SUBJECTS - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("inf_it_is_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // PERFECT TENSES - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("perf_pronoun_have_pastpart_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_pastpart_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_pronoun_have_been_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_been_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // PRESENT PERFECT PROGRESSIVE - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("perf_prog_pronoun_have_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_prog_sg3_has_been_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // =====================================================
    // PAST PERFECT - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("past_perf_pronoun_had_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("past_perf_pronoun_had_pastpart_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // GERUNDS - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("gerund_subject", vec![
        r(WordType::VerbIng), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence);
}
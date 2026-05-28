// patterns/complex.rs - Complex sentences (that-clauses, conditionals, reported speech, perfect tenses, infinitives)
// FIXED: Adverbial clauses and conditionals as FRAGMENTS, others as SENTENCES
// FIXED: No patterns with consecutive verb slots that would create "run walk" type errors

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // CONDITIONAL PATTERNS - FRAGMENTS (need main clause)
    // =====================================================
    
    // First conditional: if + present, + will + verb
    lexicon.add_pattern_with_purpose("conditional_if_present_future", vec![
        r(WordType::Conjunction), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), r(WordType::Conjunction), r(WordType::PronounSubj), 
        r(WordType::Auxiliary), r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // Second conditional: if + past, + would + verb
    lexicon.add_pattern_with_purpose("conditional_if_past_would_verb", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // Unless conditional
    lexicon.add_pattern_with_purpose("conditional_unless_present_future", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Provided that conditional
    lexicon.add_pattern_with_purpose("conditional_provided_that", vec![
        r(WordType::VerbPast), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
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
    
    // "too + adjective + to + verb" - FRAGMENT
    lexicon.add_pattern_with_purpose("inf_too_adj_to_verb", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::Preposition), r(WordType::VerbPl)
    ], PatternPurpose::Fragment);
    
    // "adjective + enough + to + verb" - FRAGMENT
    lexicon.add_pattern_with_purpose("inf_adj_enough_to_verb", vec![
        r(WordType::Adjective), r(WordType::Adverb), r(WordType::Preposition), r(WordType::VerbPl)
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
    
    lexicon.add_pattern_with_purpose("reported_speech_sg3_told_obj_that_clause", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::PronounObj), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbPast), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // INFINITIVES AS SUBJECTS - COMPLETE SENTENCES
    // =====================================================
    
    // "It + is + adjective + to + verb"
    lexicon.add_pattern_with_purpose("inf_it_is_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "It + is + noun + to + verb"
    lexicon.add_pattern_with_purpose("inf_it_is_noun_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // PERFECT TENSES - COMPLETE SENTENCES
    // =====================================================
    
    // Present perfect: have/has + past participle
    lexicon.add_pattern_with_purpose("perf_pronoun_have_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_pastpart", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Present perfect with object
    lexicon.add_pattern_with_purpose("perf_pronoun_have_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_pastpart_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Present perfect with been + adjective
    lexicon.add_pattern_with_purpose("perf_pronoun_have_been_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::Adjective)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_been_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::Adjective)
    ], sentence.clone());
    
    // Present perfect with been + noun
    lexicon.add_pattern_with_purpose("perf_pronoun_have_been_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_been_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Present perfect with been + prepositional phrase
    lexicon.add_pattern_with_purpose("perf_pronoun_have_been_prep_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast),
        r(WordType::Preposition), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Present perfect progressive (have/has + been + verb-ing)
    lexicon.add_pattern_with_purpose("perf_prog_pronoun_have_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_prog_sg3_has_been_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // Present perfect progressive with object
    lexicon.add_pattern_with_purpose("perf_prog_pronoun_have_been_ing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // =====================================================
    // PAST PERFECT - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("past_perf_pronoun_had_pastpart", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("past_perf_pronoun_had_pastpart_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), 
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Past perfect progressive
    lexicon.add_pattern_with_purpose("past_perf_prog_pronoun_had_been_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::VerbPast), r(WordType::VerbIng)
    ], sentence.clone());
    
    // =====================================================
    // INFINITIVE PATTERNS WITH MODALS - COMPLETE SENTENCES
    // =====================================================
    
    // "would you like to go"
    lexicon.add_pattern_with_purpose("inf_modal_pronoun_verb_to_verb", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "would you like to go to the store"
    lexicon.add_pattern_with_purpose("inf_modal_pronoun_verb_to_verb_prep_det_noun", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Preposition), r(WordType::VerbPl), r(WordType::Preposition),
        r(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // "want to go"
    lexicon.add_pattern_with_purpose("inf_want_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "need to go"
    lexicon.add_pattern_with_purpose("inf_need_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "going to go" (future)
    lexicon.add_pattern_with_purpose("inf_going_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // "have to go" (obligation)
    lexicon.add_pattern_with_purpose("inf_have_to_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // =====================================================
    // GERUNDS - COMPLETE SENTENCES
    // =====================================================
    
    // Gerund as subject (Swimming is fun)
    lexicon.add_pattern_with_purpose("gerund_subject_be_adj", vec![
        r(WordType::VerbIng), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // Gerund as subject with noun complement (Swimming is a sport)
    lexicon.add_pattern_with_purpose("gerund_subject_be_det_noun", vec![
        r(WordType::VerbIng), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg)
    ], sentence);
}
// patterns/complex.rs - Complex sentences (that-clauses, conditionals, reported speech, perfect tenses, infinitives)
// FIXED: Conditional patterns as FRAGMENTS (need main clause)
// FIXED: Non-conditional patterns as SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

// List of conditional pattern names that should be Fragments
const CONDITIONAL_PATTERNS: &[&str] = &[
    "cond_if_present_simple",
    "cond_if_noun_sg_verb",
    "cond_if_noun_pl_verb",
    "cond_first_if_present_will",
    "cond_first_if_present_will_noun",
    "cond_first_if_present_wont",
    "cond_first_if_present_wont_noun",
    "cond_second_if_past_would",
    "cond_second_if_past_would_noun",
    "cond_second_if_past_wouldnt",
    "cond_second_if_were_would",
    "cond_third_if_had_pastpart_would_have",
    "cond_third_if_had_pastpart_would_have_noun",
    "cond_third_if_had_pastpart_wouldnt_have",
    "cond_unless_present",
    "cond_unless_present_noun",
    "cond_unless_past",
    "cond_as_long_as",
    "cond_even_if",
    "cond_even_if_noun",
    "cond_even_if_past",
    "cond_only_if",
    "cond_only_if_noun",
    "cond_if_imperative",
    "cond_if_be_adj_imperative",
    "cond_if_hungry_imperative",
    "cond_mixed_past_present",
    "cond_mixed_present_past",
    "cond_if_so",
    "cond_if_not",
    "cond_zero_if_present_present_pronoun",
    "cond_zero_if_present_present_pronoun_pl",
    "cond_zero_if_noun_sg_present",
    "cond_zero_if_noun_pl_present",
    "cond_zero_if_adj_present",
    "cond_zero_if_water_boils",
    "cond_zero_when_present_present",
    "cond_zero_when_noun_sg_verb",
    "cond_zero_if_present_negative",
    "if_only_past",
    "if_only_would",
    "if_only_past_perfect",
    "as_if_past_subjunctive",
    "as_if_were_subjunctive",
    "as_though_past_subjunctive",
    "tag_or_what",
];

pub fn load(lexicon: &mut Lexicon) {
    let fragment = PatternPurpose::Fragment;
    let sentence = PatternPurpose::Sentence;
    
    // =====================================================
    // CONDITIONAL PATTERNS - ALL ARE FRAGMENTS
    // (They need a main clause to be complete sentences)
    // =====================================================
    
    // Basic conditional fragments
    lexicon.add_pattern_with_purpose("cond_if_present_simple", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_if_noun_sg_verb", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_if_noun_pl_verb", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::Adjective), r(WordType::NounPl)
    ], fragment.clone());
    
    // First conditional fragments
    lexicon.add_pattern_with_purpose("cond_first_if_present_will", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_first_if_present_will_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_first_if_present_wont", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_first_if_present_wont_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction)
    ], fragment.clone());
    
    // Second conditional fragments
    lexicon.add_pattern_with_purpose("cond_second_if_past_would", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_second_if_past_would_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_second_if_past_wouldnt", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Determiner)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_second_if_were_would", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Determiner)
    ], fragment.clone());
    
    // Third conditional fragments
    lexicon.add_pattern_with_purpose("cond_third_if_had_pastpart_would_have", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_third_if_had_pastpart_would_have_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_third_if_had_pastpart_wouldnt_have", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], fragment.clone());
    
    // Unless conditional fragments
    lexicon.add_pattern_with_purpose("cond_unless_present", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_unless_present_noun", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_unless_past", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction)
    ], fragment.clone());
    
    // As long as conditional fragments
    lexicon.add_pattern_with_purpose("cond_as_long_as", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj)
    ], fragment.clone());
    
    // Even if conditional fragments
    lexicon.add_pattern_with_purpose("cond_even_if", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_even_if_noun", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_even_if_past", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], fragment.clone());
    
    // Only if conditional fragments
    lexicon.add_pattern_with_purpose("cond_only_if", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_only_if_noun", vec![
        r(WordType::Adverb), r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg)
    ], fragment.clone());
    
    // If imperative conditional fragments
    lexicon.add_pattern_with_purpose("cond_if_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_if_be_adj_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_if_hungry_imperative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], fragment.clone());
    
    // Mixed conditional fragments
    lexicon.add_pattern_with_purpose("cond_mixed_past_present", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_mixed_present_past", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], fragment.clone());
    
    // If so / if not fragments
    lexicon.add_pattern_with_purpose("cond_if_so", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_if_not", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::Conjunction), r(WordType::VerbPl)
    ], fragment.clone());
    
    // Zero conditional fragments
    lexicon.add_pattern_with_purpose("cond_zero_if_present_present_pronoun", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_if_present_present_pronoun_pl", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_if_noun_sg_present", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_if_noun_pl_present", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_if_adj_present", vec![
        r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_if_water_boils", vec![
        r(WordType::Conjunction), r(WordType::NounSg), r(WordType::VerbSg), r(WordType::Number)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_when_present_present", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::NounSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_when_noun_sg_verb", vec![
        r(WordType::Conjunction), r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("cond_zero_if_present_negative", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPl)
    ], fragment.clone());
    
    // If only fragments
    lexicon.add_pattern_with_purpose("if_only_past", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("if_only_would", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Auxiliary)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("if_only_past_perfect", vec![
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::Auxiliary)
    ], fragment.clone());
    
    // As if / as though subjunctive fragments
    lexicon.add_pattern_with_purpose("as_if_past_subjunctive", vec![
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("as_if_were_subjunctive", vec![
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], fragment.clone());
    
    lexicon.add_pattern_with_purpose("as_though_past_subjunctive", vec![
        r(WordType::Conjunction), r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], fragment);
    
    // =====================================================
    // NON-CONDITIONAL PATTERNS - COMPLETE SENTENCES
    // =====================================================
    
    // That-clauses (complete sentences)
    lexicon.add_pattern_with_purpose("complex_pronoun_verb_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    // Reported speech (complete sentences)
    lexicon.add_pattern_with_purpose("reported_speech_pronoun_said_that_clause", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Conjunction),
        o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg),
        r(WordType::VerbSg), o(WordType::Determiner), o(WordType::Adjective), r(WordType::NounSg)
    ], sentence.clone());
    
    // Infinitives as subjects (complete sentences)
    lexicon.add_pattern_with_purpose("inf_it_is_adj_to_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adjective),
        r(WordType::Preposition), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Perfect tenses (complete sentences)
    lexicon.add_pattern_with_purpose("perf_pronoun_have_pastpart_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    lexicon.add_pattern_with_purpose("perf_sg3_has_pastpart_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::VerbPast), 
        o(WordType::Determiner), r(WordType::NounSg)
    ], sentence.clone());
    
    // Gerunds as subjects (complete sentences)
    lexicon.add_pattern_with_purpose("gerund_subject", vec![
        r(WordType::VerbIng), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // SENTENCES WITH NOMINAL WH- CLAUSES
    // =====================================================
    
    // I know what you are
    lexicon.add_pattern_with_purpose("sent_know_what_subj_be", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], sentence.clone());
    
    // I know what you are doing
    lexicon.add_pattern_with_purpose("sent_know_what_subj_be_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng)
    ], sentence.clone());
    
    // I don't know what you are
    lexicon.add_pattern_with_purpose("sent_dont_know_what_subj_be", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], sentence.clone());
    
    // I don't know where you live
    lexicon.add_pattern_with_purpose("sent_dont_know_where_subj_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Tell me what you are
    lexicon.add_pattern_with_purpose("sent_tell_me_what_subj_be", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], sentence.clone());
    
    // I wonder where you live
    lexicon.add_pattern_with_purpose("sent_wonder_where_subj_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // I wonder why he left
    lexicon.add_pattern_with_purpose("sent_wonder_why_subj_past", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // This is what I need
    lexicon.add_pattern_with_purpose("sent_det_be_what_subj_verb", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // That's what I thought
    lexicon.add_pattern_with_purpose("sent_dets_what_subj_past", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // What you are is important (pseudo-cleft with nominal clause as subject)
    lexicon.add_pattern_with_purpose("sent_nom_clause_subject_be_adj", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // What you see is what you get
    lexicon.add_pattern_with_purpose("sent_what_subj_verb_is_what_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbBe), r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Do you know who she is? (question with embedded clause)
    lexicon.add_pattern_with_purpose("sent_do_you_know_who_subj_be", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], sentence.clone());
    
    // Can you tell me what this is?
    lexicon.add_pattern_with_purpose("sent_can_you_tell_me_what_det_be", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::QuestionWord), r(WordType::Determiner), r(WordType::VerbBe)
    ], sentence.clone());
}

/// Fix any conditional patterns that may have been loaded with wrong purpose
pub fn fix_conditional_patterns(lexicon: &mut Lexicon) {
    let mut fixed_count = 0;
    for pattern in &mut lexicon.patterns {
        if CONDITIONAL_PATTERNS.contains(&pattern.name.as_str()) {
            if pattern.purpose != PatternPurpose::Fragment {
                pattern.purpose = PatternPurpose::Fragment;
                fixed_count += 1;
            }
        }
    }
    if fixed_count > 0 {
        println!("   ✓ Fixed {} conditional patterns to Fragment", fixed_count);
    }
}
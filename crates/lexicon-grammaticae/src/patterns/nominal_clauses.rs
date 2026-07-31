// patterns/nominal_clauses.rs - Nominal clause patterns (noun clauses)
// These are FRAGMENTS (can be subjects or objects) and COMPLETE SENTENCES

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    let valid_fragment = PatternPurpose::ValidFragment;
    
    // =====================================================
    // NOMINAL WH- CLAUSES (what you are, where you live)
    // These function as NOUNS, not questions
    // =====================================================
    
    // what + subject + be-verb
    lexicon.add_pattern_with_purpose("nom_what_subj_be", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    // what + subject + be-verb + adjective
    lexicon.add_pattern_with_purpose("nom_what_subj_be_adj", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adjective)
    ], valid_fragment.clone());
    
    // what + subject + verb
    lexicon.add_pattern_with_purpose("nom_what_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // where + subject + be-verb
    lexicon.add_pattern_with_purpose("nom_where_subj_be", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    // where + subject + verb
    lexicon.add_pattern_with_purpose("nom_where_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // when + subject + verb
    lexicon.add_pattern_with_purpose("nom_when_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // why + subject + verb
    lexicon.add_pattern_with_purpose("nom_why_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // how + subject + verb
    lexicon.add_pattern_with_purpose("nom_how_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // who + subject + verb (object question embedded)
    lexicon.add_pattern_with_purpose("nom_who_subj_verb", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // whose + noun + be-verb
    lexicon.add_pattern_with_purpose("nom_whose_noun_be", vec![
        r(WordType::QuestionWord), r(WordType::NounSg), r(WordType::VerbBe)
    ], valid_fragment.clone());
    
    // =====================================================
    // THAT-CLAUSES (that he is here)
    // =====================================================
    
    // that + clause (as noun phrase)
    lexicon.add_pattern_with_purpose("nom_that_clause", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // that + clause + be-verb + adjective
    lexicon.add_pattern_with_purpose("nom_that_clause_subject_be_adj", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // =====================================================
    // WHETHER/IF CLAUSES
    // =====================================================
    
    // whether + clause + or not
    lexicon.add_pattern_with_purpose("nom_whether_clause", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::Adverb)
    ], valid_fragment.clone());
    
    // if + clause (as noun clause)
    lexicon.add_pattern_with_purpose("nom_if_clause", vec![
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], valid_fragment.clone());
    
    // =====================================================
    // COMPLETE SENTENCES WITH NOMINAL CLAUSES
    // =====================================================
    
    // I know what you are
    lexicon.add_pattern_with_purpose("sent_know_what_subj_be", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], sentence.clone());
    
    // I know where you live
    lexicon.add_pattern_with_purpose("sent_know_where_subj_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // I don't know what you are
    lexicon.add_pattern_with_purpose("sent_dont_know_what_subj_be", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe)
    ], sentence.clone());
    
    // Tell me what you are
    lexicon.add_pattern_with_purpose("sent_tell_me_what_subj_be", vec![
        r(WordType::VerbPl), r(WordType::PronounObj), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbBe)
    ], sentence.clone());
    
    // I wonder why he left
    lexicon.add_pattern_with_purpose("sent_wonder_why_subj_past", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::QuestionWord),
        r(WordType::PronounSg3), r(WordType::VerbPast)
    ], sentence.clone());
    
    // This is what I need
    lexicon.add_pattern_with_purpose("sent_det_be_what_subj_verb", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // That's what I thought
    lexicon.add_pattern_with_purpose("sent_dets_what_subj_past", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::QuestionWord),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // What you are is important
    lexicon.add_pattern_with_purpose("sent_nom_clause_subject_be_adj", vec![
        r(WordType::QuestionWord), r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], sentence.clone());
    
    // Do you know who she is?
    lexicon.add_pattern_with_purpose("sent_do_you_know_who_subj_be", vec![
        r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::QuestionWord), r(WordType::PronounSg3), r(WordType::VerbBe)
    ], sentence.clone());
}
// patterns/relative_clauses.rs - Relative clause patterns
// FIXED: Only complete sentences with relative clauses

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // COMPLETE SENTENCES WITH RELATIVE CLAUSES
    // =====================================================
    
    // "The cat that is sleeping is tired"
    lexicon.add_pattern_with_purpose("rel_complete_singular", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // "The cats that are sleeping are tired"
    lexicon.add_pattern_with_purpose("rel_complete_plural", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // "The two cats that are sleeping are tired"
    lexicon.add_pattern_with_purpose("rel_complete_num_plural", vec![
        r(WordType::Determiner), r(WordType::Number), r(WordType::NounPl),
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::VerbPl), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
    
    // Non-defining relative clause (e.g., "John, who is my brother, lives here")
    lexicon.add_pattern_with_purpose("rel_non_defining_who", vec![
        r(WordType::NounSg), r(WordType::PronounSubj), r(WordType::VerbBe),
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPl), o(WordType::Adverb)
    ], PatternPurpose::Sentence);
    
    // Relative clause with preposition fronting (e.g., "the man to whom I spoke")
    lexicon.add_pattern_with_purpose("rel_prep_fronted_whom", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::Preposition), r(WordType::PronounObj),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);
    
    // Reduced relative clause (e.g., "the man sitting on the bench")
    lexicon.add_pattern_with_purpose("rel_reduced_ing_prep_full", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbIng),
        r(WordType::Preposition), o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);
    
    // =====================================================
    // FINITE (simple-tense) subject relative clauses
    // "The cat that sleeps is happy." / "The dog that barks runs."
    // =====================================================

    // Det Noun + rel + VerbSg + be + Adjective  ("The cat that sleeps is happy.")
    lexicon.add_pattern_with_purpose("rel_finite_sg_be_adj", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("rel_finite_pl_be_adj", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);

    // Det Noun + rel + VerbSg + main VerbSg (+ object)  ("The dog that barks runs.")
    lexicon.add_pattern_with_purpose("rel_finite_sg_verb", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::VerbSg),
        o(WordType::Determiner), o(WordType::Adjective), o(WordType::NounSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("rel_finite_pl_verb", vec![
        o(WordType::Determiner), r(WordType::NounPl),
        r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::VerbPl),
        o(WordType::Determiner), o(WordType::Adjective), o(WordType::NounSg)
    ], PatternPurpose::Sentence);

    // =====================================================
    // IT-CLEFTS  ("It was the dog that barked.", "It is the book that she reads.")
    // =====================================================

    // Subject cleft: It + be + Det Noun + rel + verb
    lexicon.add_pattern_with_purpose("cleft_subject_finite", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbPast)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("cleft_subject_finite_sg", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::PronounSubj), r(WordType::VerbSg)
    ], PatternPurpose::Sentence);

    // Object cleft: It + be + Det Noun + that + subject + verb
    lexicon.add_pattern_with_purpose("cleft_object_finite", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::VerbSg)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("cleft_object_finite_past", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe),
        r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj),
        r(WordType::VerbPast)
    ], PatternPurpose::Sentence);

    // =====================================================
    // OBJECT relative modifying the subject, then a be-predicate
    // "The book that she reads is good." / "The idea that he left is wrong."
    // =====================================================

    lexicon.add_pattern_with_purpose("rel_object_subj_be_adj", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbSg),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("rel_object_subj_past_be_adj", vec![
        o(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::VerbBe), r(WordType::Adjective)
    ], PatternPurpose::Sentence);
}
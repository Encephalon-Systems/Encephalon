// patterns/inversion.rs - Inversion patterns for emphasis

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    let sentence = PatternPurpose::Sentence;
    
    // Negative adverbial inversion (Never have I seen...)
    lexicon.add_pattern_with_purpose("inv_never_have_subj_pastpart", vec![
        r(WordType::Adverb), r(WordType::VerbPl), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Rarely does + subject + verb
    lexicon.add_pattern_with_purpose("inv_rarely_does_subj_verb", vec![
        r(WordType::Adverb), r(WordType::VerbSg), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Only then did + subject + verb
    lexicon.add_pattern_with_purpose("inv_only_then_did_subj_verb", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Not only + auxiliary + subject + verb + but also
    lexicon.add_pattern_with_purpose("inv_not_only_aux_subj_verb_but_also", vec![
        r(WordType::Adverb), r(WordType::Adverb), r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::Conjunction), r(WordType::Adverb), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // So + adjective + be + subject + that
    lexicon.add_pattern_with_purpose("inv_so_adj_be_subj_that", vec![
        r(WordType::Adverb), r(WordType::Adjective), r(WordType::VerbBe), r(WordType::PronounSubj),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Such + be + noun phrase + that
    lexicon.add_pattern_with_purpose("inv_such_be_noun_that", vec![
        r(WordType::Determiner), r(WordType::VerbBe), r(WordType::Determiner), r(WordType::NounSg),
        r(WordType::Conjunction), r(WordType::PronounSubj), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Had + subject + past participle + would have
    lexicon.add_pattern_with_purpose("inv_had_subj_pastpart_would_have", vec![
        r(WordType::VerbPast), r(WordType::PronounSubj), r(WordType::VerbPast),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Auxiliary), r(WordType::VerbPast)
    ], sentence.clone());
    
    // Were + subject + to + verb + would
    lexicon.add_pattern_with_purpose("inv_were_subj_to_verb_would", vec![
        r(WordType::VerbBe), r(WordType::PronounSubj), r(WordType::Preposition), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
    
    // Should + subject + verb + main clause
    lexicon.add_pattern_with_purpose("inv_should_subj_verb_main", vec![
        r(WordType::Auxiliary), r(WordType::PronounSubj), r(WordType::VerbPl),
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::VerbPl)
    ], sentence.clone());
}
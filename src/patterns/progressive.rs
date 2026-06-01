// patterns/progressive.rs - Progressive/continuous patterns (be + verb-ing)
// FIXED: Only complete progressive sentences

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // PROGRESSIVE SENTENCES (Subject + Be + VerbIng)
    // =====================================================
    
    // Pronoun subjects
    lexicon.add_pattern_with_purpose("prog_i_am_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_you_are_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_he_is_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_she_is_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_it_is_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_we_are_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_they_are_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    // Determiner + noun subjects
    lexicon.add_pattern_with_purpose("prog_det_noun_sg_is_ing", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_det_noun_pl_are_ing", vec![
        r(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPl), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    // Progressive with object
    lexicon.add_pattern_with_purpose("prog_pronoun_are_ing_det_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("prog_sg3_is_ing_det_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng),
        r(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Sentence);
    
    // Past progressive
    lexicon.add_pattern_with_purpose("past_prog_i_was_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("past_prog_he_was_ing", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("past_prog_they_were_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    lexicon.add_pattern_with_purpose("past_prog_det_noun_sg_was_ing", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbIng)
    ], PatternPurpose::Sentence);
    
    // Progressive + trailing adverb/adjective ("They are learning fast")
    lexicon.add_pattern_with_purpose("prog_pronoun_are_ing_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("prog_pronoun_pl_ing_adv", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::VerbIng), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("prog_sg3_is_ing_adv", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("prog_pronoun_are_ing_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Adjective)
    ], PatternPurpose::Sentence);

    lexicon.add_pattern_with_purpose("prog_det_noun_is_ing_adv", vec![
        r(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbBe), r(WordType::VerbIng), r(WordType::Adverb)
    ], PatternPurpose::Sentence);

    // =====================================================
    // REMOVED: Question patterns (handled in questions module)
    // REMOVED: Patterns without subjects
    // =====================================================
}
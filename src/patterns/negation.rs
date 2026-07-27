// patterns/negation.rs - Negation patterns (not, n't contractions)
// FIXED: All patterns have PatternPurpose::Negative

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::{r, o};

pub fn load(lexicon: &mut Lexicon) {
    // =====================================================
    // NEGATION COPULAR (be + not) - COMPLETE SENTENCES
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_copula_i_am_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_i_am_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_sg3_is_not", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_sg3_is_not_adj", vec![
        r(WordType::PronounSg3), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::Adjective)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_pronoun_are_not", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_copula_pronoun_are_not_adj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::Adjective)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // NEGATION SIMPLE PRESENT (do/does not)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_present_pronoun_do_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_present_pronoun_do_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_present_sg3_does_not_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // NEGATION PAST (did not)
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);

    // with pronoun object ("She did not call him.")
    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_verb_obj", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Negative);

    // with sg3 subject ("He did not call him.")
    lexicon.add_pattern_with_purpose("neg_past_sg3_did_not_verb_obj", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), r(WordType::PronounObj)
    ], PatternPurpose::Negative);

    // ---- Past do-support with a NOUN-PHRASE object -------------------------
    // The past family above only ever accepted a PRONOUN object, so "He did not
    // eat the bread." and "He did not walk home." were rejected while the exact
    // present-tense counterpart ("He does not eat the bread.") validated — the
    // present family has had `..._do_not_verb_noun` all along and the past one
    // simply never got it. Found by probing negation shapes after the resolver
    // work; do-support negation is far too common in prose to leave half-covered.
    //
    // The Determiner is optional in each, so a bare object ("walk home",
    // "eat bread") and a determined one ("eat the bread") share a pattern.
    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_verb_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounPl)
    ], PatternPurpose::Negative);

    lexicon.add_pattern_with_purpose("neg_past_sg3_did_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    // Full NP subject ("The teacher did not eat the bread.")
    lexicon.add_pattern_with_purpose("neg_past_det_noun_did_not_verb_noun", vec![
        o(WordType::Determiner), r(WordType::NounSg), r(WordType::VerbPast),
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    lexicon.add_pattern_with_purpose("neg_past_det_nounpl_did_not_verb_noun", vec![
        o(WordType::Determiner), r(WordType::NounPl), r(WordType::VerbPast),
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    // A second adverb may sit between the negator and the verb ("He did not
    // REALLY eat the bread", "She does not always read the book"). The negator
    // itself occupies the first Adverb slot, so an extra optional one is needed.
    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_adv_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    lexicon.add_pattern_with_purpose("neg_past_pronoun_did_not_adv_verb_noun_pl", vec![
        r(WordType::PronounSubj), r(WordType::VerbPast), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounPl)
    ], PatternPurpose::Negative);

    lexicon.add_pattern_with_purpose("neg_present_pronoun_does_not_adv_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::Adverb), r(WordType::VerbPl),
        o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    // The present tense had the same bare-object hole: "He does not walk home."
    // (VerbSg operator, no determiner) matched nothing.
    lexicon.add_pattern_with_purpose("neg_present_sg3_does_not_verb_noun", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    lexicon.add_pattern_with_purpose("neg_present_pronoun_does_not_verb_noun", vec![
        r(WordType::PronounSubj), r(WordType::VerbSg), r(WordType::Adverb),
        r(WordType::VerbPl), o(WordType::Determiner), r(WordType::NounSg)
    ], PatternPurpose::Negative);

    // =====================================================
    // CONTRACTIONS
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_cont_dont_verb", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_cont_doesnt_verb", vec![
        r(WordType::PronounSg3), r(WordType::VerbSg), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_cont_cant_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_cont_wont_verb", vec![
        r(WordType::PronounSubj), r(WordType::Auxiliary), r(WordType::Adverb), r(WordType::VerbPl)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // NEGATION PROGRESSIVE
    // =====================================================
    
    lexicon.add_pattern_with_purpose("neg_prog_i_am_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbBe), r(WordType::Adverb), r(WordType::VerbIng)
    ], PatternPurpose::Negative);
    
    lexicon.add_pattern_with_purpose("neg_prog_pronoun_are_not_ing", vec![
        r(WordType::PronounSubj), r(WordType::VerbPl), r(WordType::Adverb), r(WordType::VerbIng)
    ], PatternPurpose::Negative);
    
    // =====================================================
    // REMOVED: Incomplete negation patterns (fragments)
    // =====================================================
}
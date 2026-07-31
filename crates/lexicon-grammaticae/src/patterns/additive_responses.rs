// patterns/additive_responses.rs - Additive / agreement responses.
// "So do I", "So am I", "Neither do they", "Neither is she", "Me too".
// These echo a preceding clause's polarity with subject-auxiliary inversion.
// "so" and "neither" each resolve to more than one part of speech, so the leading
// slot is authored in every plausible tagging to stay robust to the resolver.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // Leading "so" tags as either a conjunction or a degree adverb; cover both.
    for (tag, lead) in [(Conjunction, "conj"), (Adverb, "adv")] {
        // "So do I", "So did he", "So will they" (auxiliary inversion)
        lexicon.add_pattern_with_purpose(&format!("addr_so_{lead}_aux_subj"), vec![
            r(tag.clone()), r(Auxiliary), r(PronounSubj),
        ], s.clone());

        // "So am I", "So is she", "So were they" (copular inversion)
        lexicon.add_pattern_with_purpose(&format!("addr_so_{lead}_be_subj"), vec![
            r(tag.clone()), r(VerbBe), r(PronounSubj),
        ], s.clone());

        // "So have I", "So have they" (perfect auxiliary "have")
        lexicon.add_pattern_with_purpose(&format!("addr_so_{lead}_vpl_subj"), vec![
            r(tag.clone()), r(VerbPl), r(PronounSubj),
        ], s.clone());

        // "So has she" (third-person "has")
        lexicon.add_pattern_with_purpose(&format!("addr_so_{lead}_vsg_subj"), vec![
            r(tag.clone()), r(VerbSg), r(PronounSubj),
        ], s.clone());
    }

    // Leading "neither" tags as either a conjunction or a quantity adjective.
    for (tag, lead) in [(Conjunction, "conj"), (Adjective, "adj")] {
        // "Neither do I", "Neither did he"
        lexicon.add_pattern_with_purpose(&format!("addr_neither_{lead}_aux_subj"), vec![
            r(tag.clone()), r(Auxiliary), r(PronounSubj),
        ], s.clone());

        // "Neither am I", "Neither is she"
        lexicon.add_pattern_with_purpose(&format!("addr_neither_{lead}_be_subj"), vec![
            r(tag.clone()), r(VerbBe), r(PronounSubj),
        ], s.clone());

        // "Neither have I"
        lexicon.add_pattern_with_purpose(&format!("addr_neither_{lead}_vpl_subj"), vec![
            r(tag.clone()), r(VerbPl), r(PronounSubj),
        ], s.clone());

        // "Neither has she"
        lexicon.add_pattern_with_purpose(&format!("addr_neither_{lead}_vsg_subj"), vec![
            r(tag.clone()), r(VerbSg), r(PronounSubj),
        ], s.clone());
    }

    // Short object-pronoun responses: "Me too", "Me neither", "You too".
    lexicon.add_pattern_with_purpose("addr_obj_too", vec![
        r(PronounObj), r(Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("addr_obj_neither_conj", vec![
        r(PronounObj), r(Conjunction),
    ], s.clone());

    lexicon.add_pattern_with_purpose("addr_obj_neither_adj", vec![
        r(PronounObj), r(Adjective),
    ], s);
}

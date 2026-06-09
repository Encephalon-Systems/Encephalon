// patterns/discourse_connective.rs - Sentence-initial conjunctive adverbs linking
// to prior discourse, followed by a full clause.
// "However he left", "Therefore we agree", "Moreover it works",
// "Nevertheless they tried", "Meanwhile she waited", "Consequently we lost".
//
// Tagging notes: the connective (however/therefore/moreover/nevertheless/...) → Adverb.
// Commas after it are stripped by the tokenizer. The trailing clause carries its own
// agreement. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // connective + pronoun subject + verb (each tense)
    lexicon.add_pattern_with_purpose("disc_adv_subj_vpast", vec![
        r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_subj_vsg", vec![
        r(Adverb), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_subj_vpl", vec![
        r(Adverb), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_subj_be_adj", vec![
        r(Adverb), r(PronounSubj), r(VerbBe), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_subj_be_np", vec![
        r(Adverb), r(PronounSubj), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_subj_aux_verb", vec![
        r(Adverb), r(PronounSubj), r(Auxiliary), r(VerbPl),
    ], s.clone());

    // connective + verb + object
    lexicon.add_pattern_with_purpose("disc_adv_subj_vpast_obj", vec![
        r(Adverb), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_subj_vpl_obj", vec![
        r(Adverb), r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    // connective + NP subject + verb
    lexicon.add_pattern_with_purpose("disc_adv_det_noun_vpast", vec![
        r(Adverb), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_det_noun_vsg", vec![
        r(Adverb), r(Determiner), r(NounSg), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_det_noun_pl_vpl", vec![
        r(Adverb), r(Determiner), r(NounPl), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_adv_det_noun_be_adj", vec![
        r(Adverb), r(Determiner), r(NounSg), r(VerbBe), r(Adjective),
    ], s.clone());

    // connective + existential
    lexicon.add_pattern_with_purpose("disc_adv_there_be_np", vec![
        r(Adverb), r(Adverb), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());

    // two-word connective ("even so", "in fact") fronted
    lexicon.add_pattern_with_purpose("disc_adv_adv_subj_vpast", vec![
        r(Adverb), r(Adverb), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("disc_prep_noun_subj_vpast", vec![
        r(Preposition), r(NounSg), r(PronounSubj), r(VerbPast),
    ], s);
}

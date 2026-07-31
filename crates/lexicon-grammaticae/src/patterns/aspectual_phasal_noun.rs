// patterns/aspectual_phasal_noun.rs - phasal/continuative verbs + particle + activity.
// "He kept on talking", "They went on working", "She ended up leaving",
// "He burst out laughing", "We carried on regardless".
//
// Tagging notes: the activity gerund after these particles resolves to NounSg, the
// particle to Preposition ("on") or Adverb ("up"/"out"). COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // "SUBJ kept/went on ACTIVITY" (on → Preposition)
    lexicon.add_pattern_with_purpose("phasal_vpast_prep_noun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vsg_prep_noun", vec![
        r(PronounSubj), r(VerbSg), r(Preposition), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vpl_prep_noun", vec![
        r(PronounSubj), r(VerbPl), r(Preposition), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_detnoun_vpast_prep_noun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Preposition), r(NounSg),
    ], s.clone());

    // "SUBJ ended up / burst out ACTIVITY" (up/out → Adverb)
    lexicon.add_pattern_with_purpose("phasal_vpast_adv_noun", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vbase_adv_noun", vec![
        r(PronounSubj), r(VerbBase), r(Adverb), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vsg_adv_noun", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_detnoun_vpast_adv_noun", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Adverb), r(NounSg),
    ], s.clone());

    // with following object/PP: "He kept on reading the book"
    lexicon.add_pattern_with_purpose("phasal_vpast_prep_noun_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(NounSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vpast_adv_noun_prep_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // "SUBJ carried on ADV" / "went on with NP"
    lexicon.add_pattern_with_purpose("phasal_vpast_prep_adv", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vpast_prep_prep_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Preposition), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());

    // "SUBJ gave up ACTIVITY" / "took up ACTIVITY"
    lexicon.add_pattern_with_purpose("phasal_vpast_adv_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Adverb), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_vsg_adv_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Adverb), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("phasal_pl_detnoun_vpl_prep_noun", vec![
        r(Determiner), r(NounPl), r(VerbPl), r(Preposition), r(NounSg),
    ], s);
}

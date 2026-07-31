// patterns/perception_causative.rs - Perception and causative verbs taking a bare
// infinitive or a participle complement.
// "I saw him leave", "I heard her singing", "We watched the players run",
// "I let them go home", "I helped her carry it".
// The complement verb appears in its bare (VerbPl) form or as an -ing participle.
// All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // PERCEPTION VERB + OBJECT + BARE INFINITIVE
    // "I saw him leave", "She sees him leave"
    // =========================================================

    lexicon.add_pattern_with_purpose("perc_vpast_obj_verb", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpl_obj_verb", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vsg_obj_verb", vec![
        r(PronounSubj), r(VerbSg), r(PronounObj), r(VerbPl),
    ], s.clone());

    // noun object: "I saw the man leave"
    lexicon.add_pattern_with_purpose("perc_vpast_det_noun_verb", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpast_det_noun_pl_verb", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounPl), r(VerbPl),
    ], s.clone());

    // =========================================================
    // PERCEPTION VERB + OBJECT + PRESENT PARTICIPLE
    // "I saw him leaving", "She hears him singing"
    // =========================================================

    lexicon.add_pattern_with_purpose("perc_vpast_obj_ing", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpl_obj_ing", vec![
        r(PronounSubj), r(VerbPl), r(PronounObj), r(VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vsg_obj_ing", vec![
        r(PronounSubj), r(VerbSg), r(PronounObj), r(VerbIng),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpast_det_noun_ing", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbIng),
    ], s.clone());

    // participle taking its own object: "I saw him reading a book"
    lexicon.add_pattern_with_purpose("perc_vpast_obj_ing_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbIng), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // COMPLEMENT VERB WITH ITS OWN OBJECT / ADJUNCT
    // "I saw him kick the ball", "I let them go home"
    // =========================================================

    lexicon.add_pattern_with_purpose("perc_vpast_obj_verb_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbPl), r(Determiner), r(NounSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpast_obj_verb_adv", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbPl), r(Adverb),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpast_obj_verb_obj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbPl), r(PronounObj),
    ], s.clone());

    lexicon.add_pattern_with_purpose("perc_vpast_obj_verb_prep_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(VerbPl),
        r(Preposition), r(Determiner), r(NounSg),
    ], s);
}

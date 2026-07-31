// patterns/object_complement.rs - Complex-transitive frames where the object is
// followed by a predicative complement (noun, adjective) — object-complement and
// resultative constructions.
// "They elected him president", "We consider it important",
// "She painted the wall red", "He wiped the table clean",
// "They made her angry", "We found the film boring".
//
// All are COMPLETE SENTENCES. Past-tense matrix verbs are exempt from the
// agreement walk; present frames keep subject/verb agreement.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // ---- pronoun object + NOUN complement: "They elected him president" ----
    lexicon.add_pattern_with_purpose("objc_past_pron_noun", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_past_pron_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Determiner), r(NounSg),
    ], s.clone());

    // ---- pronoun object + ADJECTIVE complement: "They made her angry" ----
    lexicon.add_pattern_with_purpose("objc_past_pron_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_past_pron_adv_adj", vec![
        r(PronounSubj), r(VerbPast), r(PronounObj), r(Adverb), r(Adjective),
    ], s.clone());

    // present "consider"-class (it tags as PronounSubj after the verb):
    // "We consider it important"
    lexicon.add_pattern_with_purpose("objc_pres_pron_adj", vec![
        r(PronounSubj), r(VerbPl), r(PronounSubj), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_pres_base_pron_adj", vec![
        r(PronounSubj), r(VerbBase), r(PronounSubj), r(Adjective),
    ], s.clone());

    // ---- NP object + ADJECTIVE complement (resultative): ----
    // "She painted the wall red", "He wiped the table clean"
    lexicon.add_pattern_with_purpose("objc_past_det_noun_adj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_past_det_noun_adv_adj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Adverb), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_past_det_noun_pl_adj", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounPl), r(Adjective),
    ], s.clone());

    // ---- NP object + NOUN complement: "They named the baby a name" ----
    lexicon.add_pattern_with_purpose("objc_past_det_noun_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(Determiner), r(NounSg),
    ], s.clone());

    // ---- "find / keep / leave" + object + complement (present plural) ----
    // "We find the film boring", "They keep the door open"
    lexicon.add_pattern_with_purpose("objc_pres_det_noun_adj", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_pres_det_noun_adv_adj", vec![
        r(PronounSubj), r(VerbPl), r(Determiner), r(NounSg), r(Adverb), r(Adjective),
    ], s.clone());

    // present 3rd-singular: "She keeps the room clean"
    lexicon.add_pattern_with_purpose("objc_sg_det_noun_adj", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Adjective),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_sg_pron_adj", vec![
        r(PronounSubj), r(VerbSg), r(PronounObj), r(Adjective),
    ], s.clone());

    // ---- NP subject + object complement (past): "The judges named her winner" ----
    lexicon.add_pattern_with_purpose("objc_npsubj_past_pron_noun", vec![
        r(Determiner), r(NounPl), r(VerbPast), r(PronounObj), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("objc_npsubj_past_det_noun_adj", vec![
        r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(Adjective),
    ], s);
}

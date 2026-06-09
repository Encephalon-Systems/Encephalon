// patterns/locative_inversion.rs - Locative/directional inversion, where a fronted
// place/direction expression is followed by verb + subject.
// "On the hill stood a castle", "Here comes the bus", "There goes the train",
// "Down came the rain", "In the box were three kittens".
//
// Tagging notes: fronted directional adverbs (here/there/down/up/away) → Adverb;
// the verb precedes its postposed subject. Number agreement is between the verb and
// the postposed subject (e.g. "Here come the buses" → come + buses). Past-tense
// verbs are exempt. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // PP-FRONTED inversion: "On the hill stood a castle"
    // =========================================================
    lexicon.add_pattern_with_purpose("locinv_pp_vpast_det_noun", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_pp_vpast_det_adj_noun", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_pp_be_det_noun", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_pp_be_num_noun_pl", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbBe), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_pp_vpast_num_noun_pl", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Number), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_pp_vsg_det_noun", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // ADVERB-FRONTED inversion: "Here comes the bus", "Down came the rain"
    // =========================================================
    lexicon.add_pattern_with_purpose("locinv_adv_vsg_det_noun", vec![
        r(Adverb), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_adv_vpl_det_noun_pl", vec![
        r(Adverb), r(VerbPl), r(Determiner), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_adv_vpast_det_noun", vec![
        r(Adverb), r(VerbPast), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_adv_vpast_det_noun_pl", vec![
        r(Adverb), r(VerbPast), r(Determiner), r(NounPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_adv_vsg_det_adj_noun", vec![
        r(Adverb), r(VerbSg), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_adv_vsg_pron", vec![
        r(Adverb), r(VerbSg), r(PronounSubj),
    ], s.clone());

    // =========================================================
    // ADVERB + ADVERB-fronted / stacked: "Right here comes trouble"
    // =========================================================
    lexicon.add_pattern_with_purpose("locinv_adv_adv_vsg_det_noun", vec![
        r(Adverb), r(Adverb), r(VerbSg), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_adv_vsg_noun", vec![
        r(Adverb), r(VerbSg), r(NounSg),
    ], s.clone());

    // =========================================================
    // PP-fronted with a stacked second PP: "Beyond the gate lay a garden"
    // =========================================================
    lexicon.add_pattern_with_purpose("locinv_pp_vpast_det_noun_pp", vec![
        r(Preposition), r(Determiner), r(NounSg), r(VerbPast), r(Determiner), r(NounSg), r(Preposition), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("locinv_pp_pl_be_det_noun", vec![
        r(Preposition), r(Determiner), r(NounPl), r(VerbBe), r(Determiner), r(NounSg),
    ], s);
}

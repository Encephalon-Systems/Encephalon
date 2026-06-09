// patterns/as_clauses.rs - "as" used as a manner/reason/time subordinator and as a
// role-marking preposition.
// "As you know, he left", "He works as a teacher", "Do as I say",
// "She sang as she walked", "As it rained, we stayed in".
//
// Tagging notes: "as" → Conjunction throughout; the pronoun right after a fronted
// "as" resolves to PronounObj ("as you know" → you:PronounObj). The matrix clause
// keeps its own agreement. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // FRONTED "As ... , main clause"
    // "As you know, he left"
    // =========================================================
    lexicon.add_pattern_with_purpose("as_front_obj_verb_subj_vpast", vec![
        r(Conjunction), r(PronounObj), r(VerbPl), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_front_subj_verb_subj_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPl), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_front_subj_vpast_subj_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_front_det_noun_vpast_subj_vpast", vec![
        r(Conjunction), r(Determiner), r(NounSg), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_front_subj_vpast_subj_aux", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(Auxiliary), r(VerbBase),
    ], s.clone());

    // =========================================================
    // ROLE "as" — verb + as + NP
    // "He works as a teacher", "She serves as a guide"
    // =========================================================
    lexicon.add_pattern_with_purpose("as_role_sg_det_noun", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_role_pl_det_noun", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_role_past_det_noun", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_role_sg_det_adj_noun", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(Determiner), r(Adjective), r(NounSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_role_npsubj_sg_det_noun", vec![
        r(Determiner), r(NounSg), r(VerbSg), r(Conjunction), r(Determiner), r(NounSg),
    ], s.clone());

    // =========================================================
    // MEDIAL manner "as" — main clause + as + clause
    // "Do as I say", "She sang as she walked", "He acts as he pleases"
    // =========================================================
    lexicon.add_pattern_with_purpose("as_manner_imper_subj_verb", vec![
        r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_manner_subj_vpast_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_manner_subj_vsg_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(Conjunction), r(PronounSubj), r(VerbSg),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_manner_subj_vpl_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(Conjunction), r(PronounSubj), r(VerbPl),
    ], s.clone());

    // =========================================================
    // "as ... as" already lives in comparison_equative; here "the same as":
    // "It works the same as before"
    // =========================================================
    lexicon.add_pattern_with_purpose("as_same_subj_vsg_det_noun_as_adv", vec![
        r(PronounSubj), r(VerbSg), r(Determiner), r(NounSg), r(Conjunction), r(Adverb),
    ], s.clone());
    lexicon.add_pattern_with_purpose("as_front_subj_vsg_subj_vsg", vec![
        r(Conjunction), r(PronounSubj), r(VerbSg), r(PronounSubj), r(VerbSg),
    ], s);
}

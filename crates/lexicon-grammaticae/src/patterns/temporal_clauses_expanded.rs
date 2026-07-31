// patterns/temporal_clauses_expanded.rs - Temporal subordinate clauses in both
// fronted and trailing position.
// "While he slept we left", "I was cooking when he arrived",
// "I left when he arrived", "I left before he arrived",
// "I waited until the rain stopped".
//
// Tagging/agreement notes:
//   * while/whenever resolve to conjunctions and do NOT trigger the validator's
//     wh-question routing, so they are safe in fronted position.
//   * when/where resolve to question words; fronting them would route the sentence
//     to the question matcher, so they appear only mid-sentence (trailing).
//   * before/after/until resolve to (temporal) prepositions.
//   * The agreement walk locks onto the first clause's subject, so the second
//     clause's verb is kept past-tense (exempt from the check) where the subjects
//     differ. All are COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let s = PatternPurpose::Sentence;
    use WordType::*;

    // =========================================================
    // FRONTED CONJUNCTION CLAUSE (while / whenever) + MAIN CLAUSE
    // =========================================================

    lexicon.add_pattern_with_purpose("tempx_front_conj_subj_vpast_main_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_front_conj_subj_vpast_main_det_noun_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // fronted progressive clause keeps its own subject ("While I was cooking ...")
    lexicon.add_pattern_with_purpose("tempx_front_conj_subj_be_ing_main_vpast", vec![
        r(Conjunction), r(PronounSubj), r(VerbBe), r(VerbIng), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_front_conj_det_noun_vpast_main_det_noun_vpast", vec![
        r(Conjunction), r(Determiner), r(NounSg), r(VerbPast),
        r(Determiner), r(NounSg), r(VerbPast),
    ], s.clone());

    // =========================================================
    // MAIN CLAUSE + TRAILING "WHEN" CLAUSE (when = question word, mid-sentence)
    // =========================================================

    lexicon.add_pattern_with_purpose("tempx_main_vpast_when_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_main_be_ing_when_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(VerbIng), r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_main_vsg_when_subj_vsg", vec![
        r(PronounSubj), r(VerbSg), r(QuestionWord), r(PronounSubj), r(VerbSg),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_main_vpl_when_subj_vpl", vec![
        r(PronounSubj), r(VerbPl), r(QuestionWord), r(PronounSubj), r(VerbPl),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_main_vpast_det_noun_when_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Determiner), r(NounSg),
        r(QuestionWord), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // =========================================================
    // MAIN CLAUSE + TRAILING CONJUNCTION CLAUSE (while)
    // =========================================================

    lexicon.add_pattern_with_purpose("tempx_main_vpast_conj_subj_vpast", vec![
        r(PronounSubj), r(VerbPast), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    lexicon.add_pattern_with_purpose("tempx_main_be_ing_conj_subj_vpast", vec![
        r(PronounSubj), r(VerbBe), r(VerbIng), r(Conjunction), r(PronounSubj), r(VerbPast),
    ], s.clone());

    // =========================================================
    // PREPOSITIONAL SUBORDINATORS: before / after / until + clause
    // =========================================================
    //
    // A "main clause PREP clause" family is deliberately NOT emitted here. The
    // slot system is POS-only, so `r(Preposition)` matches ANY preposition
    // between two finite clauses and validates ungrammatical strings — a
    // preposition takes a noun-phrase object, not a finite clause ("they slept
    // IN the dog ran", "they heightened IN her castanet photoed"). Only true
    // temporal subordinators ("after"/"before"/"until"/"once") introduce a
    // clause, and those are handled precisely BY WORD by the validator's
    // trailing-subordination split (its SUBORDINATORS list), which accepts the
    // legitimate cases ("they slept after they ran") without the false positives.
    // This mirrors the same removal in patterns/advanced/multi_clause.rs.
    let _ = s;
}

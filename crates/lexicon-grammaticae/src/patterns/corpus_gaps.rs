// patterns/corpus_gaps.rs - patterns surfaced by reading a real prose corpus.
//
// When the engine read the Markdown history-file corpus, a diagnostic isolated
// the sentences it REJECTED even though every word was known (no Unknown tags) —
// the cleanest signal of a genuinely missing pattern, as opposed to proper-noun
// gaps or section-heading fragments. Two clearly-grammatical, generalizable
// families came out of that scan and are added here:
//
//   1. Plural / bare-noun PREDICATE NOMINATIVE ("They are friends.", "We are
//      students.", "The men are soldiers."). The catalogue accepted singular
//      "She is a teacher." but not the plural-noun predicate.
//   2. The "not A, but B" PREDICATE CORRELATIVE ("It is not an end but a
//      beginning.", "They are not enemies but friends.") — the corrective
//      construction where a predicate is denied and replaced.
//
// Subject-VERB agreement is still enforced centrally by the matcher, so these
// frames cannot validate "they is friends". Predicate-nominative NUMBER, however,
// is not checked anywhere in the engine (it already accepted "they are friend"
// before these patterns existed), so "he is teachers" is over-generated for the
// same reason — a pre-existing limitation, not one introduced here. The plural
// predicate is the common, important case ("They are friends."). COMPLETE SENTENCES.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    use WordType::*;
    let s = PatternPurpose::Sentence;

    // ---- 1. plural / bare-noun predicate nominative ----
    // they are friends / we are students
    lexicon.add_pattern_with_purpose(
        "cg_pred_nom_pron_be_nounpl",
        vec![r(PronounSubj), r(VerbBe), r(NounPl)],
        s.clone(),
    );
    // they are good friends
    lexicon.add_pattern_with_purpose(
        "cg_pred_nom_pron_be_adj_nounpl",
        vec![r(PronounSubj), r(VerbBe), r(Adjective), r(NounPl)],
        s.clone(),
    );
    // the men are soldiers
    lexicon.add_pattern_with_purpose(
        "cg_pred_nom_detpl_be_nounpl",
        vec![r(Determiner), r(NounPl), r(VerbBe), r(NounPl)],
        s.clone(),
    );
    // the men are brave soldiers
    lexicon.add_pattern_with_purpose(
        "cg_pred_nom_detpl_be_adj_nounpl",
        vec![r(Determiner), r(NounPl), r(VerbBe), r(Adjective), r(NounPl)],
        s.clone(),
    );
    // dogs are animals
    lexicon.add_pattern_with_purpose(
        "cg_pred_nom_barepl_be_nounpl",
        vec![r(NounPl), r(VerbBe), r(NounPl)],
        s.clone(),
    );

    // ---- 2. "not A, but B" predicate correlative ----
    // ("not" tags as Adverb, "but" as Conjunction.)
    // it is not an end but a beginning
    lexicon.add_pattern_with_purpose(
        "cg_not_but_pron_det_noun",
        vec![
            r(PronounSubj), r(VerbBe), r(Adverb),
            r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg),
        ],
        s.clone(),
    );
    // they are not enemies but friends
    lexicon.add_pattern_with_purpose(
        "cg_not_but_pron_nounpl",
        vec![
            r(PronounSubj), r(VerbBe), r(Adverb),
            r(NounPl), r(Conjunction), r(NounPl),
        ],
        s.clone(),
    );
    // the war is not an end but a beginning
    lexicon.add_pattern_with_purpose(
        "cg_not_but_np_det_noun",
        vec![
            r(Determiner), r(NounSg), r(VerbBe), r(Adverb),
            r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg),
        ],
        s.clone(),
    );
    // he is not strong but wise (predicate-adjective correlative)
    lexicon.add_pattern_with_purpose(
        "cg_not_but_pron_adj",
        vec![
            r(PronounSubj), r(VerbBe), r(Adverb),
            r(Adjective), r(Conjunction), r(Adjective),
        ],
        s.clone(),
    );
}

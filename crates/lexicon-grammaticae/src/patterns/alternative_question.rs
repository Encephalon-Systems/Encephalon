// patterns/alternative_question.rs - either/or alternative questions.
//   "Do you want tea or coffee?"
//   "Is it red or blue?"
//
// Tagging: do-support "do" resolves to VerbPl; the alternatives are joined by
// Conjunction ("or"). QUESTIONS.

use crate::lexicon::{Lexicon, WordType, PatternPurpose};
use super::r;

pub fn load(lexicon: &mut Lexicon) {
    let q = PatternPurpose::Question;
    use WordType::*;

    // "Do you want tea or coffee?"
    lexicon.add_pattern_with_purpose("altq_do_v_n_or_n", vec![
        r(VerbPl), r(PronounSubj), r(VerbPl), r(NounSg), r(Conjunction), r(NounSg),
    ], q.clone());
    // "Is it red or blue?"
    lexicon.add_pattern_with_purpose("altq_be_adj_or_adj", vec![
        r(VerbBe), r(PronounSubj), r(Adjective), r(Conjunction), r(Adjective),
    ], q.clone());
    // "Is it a cat or a dog?"
    lexicon.add_pattern_with_purpose("altq_be_n_or_n", vec![
        r(VerbBe), r(PronounSubj), r(Determiner), r(NounSg), r(Conjunction), r(Determiner), r(NounSg),
    ], q.clone());

    // "X or not?" polar alternatives - the second alternative is the bare
    // negator "not" (Adverb) joined by "or" (Conjunction).
    // "Are you coming or not?" (be + progressive)
    lexicon.add_pattern_with_purpose("altq_be_ving_or_not", vec![
        r(VerbBe), r(PronounSubj), r(VerbIng), r(Conjunction), r(Adverb),
    ], q.clone());
    // "Is it red or not?" / "Are you ready or not?" (be + predicate adjective)
    lexicon.add_pattern_with_purpose("altq_be_adj_or_not", vec![
        r(VerbBe), r(PronounSubj), r(Adjective), r(Conjunction), r(Adverb),
    ], q.clone());
    // "Do you want it or not?" (do-support; "it" -> PronounSubj sentence-medially)
    lexicon.add_pattern_with_purpose("altq_do_v_obj_or_not", vec![
        r(VerbPl), r(PronounSubj), r(VerbPl), r(PronounSubj), r(Conjunction), r(Adverb),
    ], q.clone());
    // "Will you help or not?" / "Can you help or not?" (the modal homograph tags
    // VerbBase sentence-initially; "you"/"we" stay PronounSubj — the subject).
    lexicon.add_pattern_with_purpose("altq_modal_v_or_not", vec![
        r(VerbBase), r(PronounSubj), r(VerbPl), r(Conjunction), r(Adverb),
    ], q.clone());
    // "Should we go or not?" / "Could you help or not?" (modal -> Auxiliary).
    lexicon.add_pattern_with_purpose("altq_aux_v_or_not", vec![
        r(Auxiliary), r(PronounSubj), r(VerbPl), r(Conjunction), r(Adverb),
    ], q);
}
